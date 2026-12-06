use crate::{
  sync::{Arc, AtomicCell, AtomicWaker},
  tls::Alert,
};
use core::{future::poll_fn, task::Poll};

/// The RFC requires all parties (Client or Server) to send back some types of TLS records.
///
/// `WTX` automatically enforces such behavior in sequential code but how is the reader part
/// going to access the writer part in concurrent scenarios? In fact, there are numerous ways
/// to approach this and the choice is yours to make.
///
/// You can see this structure as a channel between the reader and the writer. Examples about
/// possible utilizations are available in the `wtx-examples` directory.
#[derive(Clone, Debug)]
pub struct TlsStreamChannel<const IS_CLIENT: bool> {
  inner: Arc<(AtomicCell<Option<TlsStreamChannelData>>, AtomicWaker)>,
}

impl<const IS_CLIENT: bool> TlsStreamChannel<IS_CLIENT> {
  pub(crate) fn new() -> Self {
    Self { inner: Arc::new((AtomicCell::new(None), AtomicWaker::new())) }
  }

  /// Awaits special records sent by the concurrent reader part. It should probably be called
  /// within a loop.
  ///
  /// The future returned by this method is cancel-safe in the sense that it does not owns
  /// temporary internal data.
  #[inline]
  pub async fn listen(&self) -> TlsStreamChannelData {
    poll_fn(|cx| {
      self.inner.1.register(cx.waker());
      if let Some(elem) = self.inner.0.update(|_curr| None) {
        Poll::Ready(elem)
      } else {
        Poll::Pending
      }
    })
    .await
  }

  pub(crate) fn update(&self, data: TlsStreamChannelData) {
    let _ = self.inner.0.update(|_curr| Some(data));
    self.inner.1.wake();
  }
}

/// Data returned by the [`TlsStreamChannel::listen`] method. Should be handed to the writer part.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TlsStreamChannelData {
  frame: TlsStreamChannelFrame,
}

impl TlsStreamChannelData {
  #[inline]
  pub(crate) const fn new(frame: TlsStreamChannelFrame) -> Self {
    Self { frame }
  }

  #[inline]
  pub(crate) const fn frame(self) -> TlsStreamChannelFrame {
    self.frame
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TlsStreamChannelFrame {
  Alert(Alert),
  /// The frame cannot remain here because the RFC requires an immediate reply and also because
  /// of concurrent scenarios.
  ///
  /// For example, after this variant is issued but before the channel enters the branch,
  /// someone else might write an application data frame.
  ///
  /// See the `key_update_reply` field of [`crate::tls::tls_stream_common::TlsStreamCommon`].
  KeyUpdate,
}
