use crate::{
  collections::ArrayVectorCopy,
  sync::{Arc, AtomicCell, AtomicWaker},
  tls::{TlsStreamChannel, TlsStreamChannelData},
  web_socket::{FrameControlArray, MAX_CONTROL_PAYLOAD_LEN, OpCode},
};
use core::{future::poll_fn, pin::pin, task::Poll};

type WsTy =
  (AtomicCell<Option<(OpCode, ArrayVectorCopy<u8, MAX_CONTROL_PAYLOAD_LEN>)>>, AtomicWaker);

/// The RFC requires all parties (Client or Server) to send back some types of frames.
///
/// `WTX` automatically enforces such behavior in sequential code but how is the reader part
/// going to access the writer part in concurrent scenarios? In fact, there are numerous ways
/// to approach this and the choice is yours to make.
///
/// You can see this structure as a channel between the reader and the writer. Examples about
/// possible utilizations are available in the `wtx-examples` directory.
///
/// #### Noteworthy
///
/// Reply frames sent without the usage of [`WebSocketChannel`] in concurrent scenarios are not
/// RFC-6455 compliant. Moreover, TLS data is also handled by this structure.
#[derive(Clone, Debug)]
pub struct WebSocketChannel<const IS_CLIENT: bool> {
  tls: TlsStreamChannel<IS_CLIENT>,
  ws: Arc<WsTy>,
}

impl<const IS_CLIENT: bool> WebSocketChannel<IS_CLIENT> {
  pub(crate) fn new(tls: TlsStreamChannel<IS_CLIENT>) -> Self {
    Self { tls, ws: Arc::new((AtomicCell::new(None), AtomicWaker::new())) }
  }

  /// Awaits special frames sent by the concurrent reader part. It should probably be
  /// called within a loop.
  ///
  /// The future returned by this method is cancel-safe in the sense that it does not owns
  /// temporary internal data.
  #[inline]
  pub async fn listen(&self) -> WebSocketChannelData {
    let mut tls_fut = pin!(self.tls.listen());
    let mut ws_fut = pin!(self.do_listen());
    poll_fn(|cx| {
      let data = match (tls_fut.as_mut().poll(cx), ws_fut.as_mut().poll(cx)) {
        (Poll::Ready(tls), Poll::Ready(ws)) => {
          WebSocketChannelData { tls: Some(tls), ws: Some(ws) }
        }
        (Poll::Ready(tls), Poll::Pending) => WebSocketChannelData { tls: Some(tls), ws: None },
        (Poll::Pending, Poll::Ready(ws)) => WebSocketChannelData { tls: None, ws: Some(ws) },
        (Poll::Pending, Poll::Pending) => return Poll::Pending,
      };
      Poll::Ready(data)
    })
    .await
  }

  pub(crate) fn update(&self, data: (OpCode, ArrayVectorCopy<u8, MAX_CONTROL_PAYLOAD_LEN>)) {
    let _ = self.ws.0.update(|_prev| Some(data));
    self.ws.1.wake();
  }

  async fn do_listen(&self) -> FrameControlArray {
    poll_fn(|cx| {
      self.ws.1.register(cx.waker());
      let frame = self.ws.0.update(|_curr| None);
      if let Some((op_code, payload)) = frame {
        Poll::Ready(FrameControlArray::new(true, op_code, payload, 0))
      } else {
        Poll::Pending
      }
    })
    .await
  }
}

/// Data returned by the [`WebSocketChannel::listen`] method. Should be handed to the writer part.
#[derive(Debug)]
pub struct WebSocketChannelData {
  pub(crate) tls: Option<TlsStreamChannelData>,
  pub(crate) ws: Option<FrameControlArray>,
}
