use crate::{
  client_api_framework::{
    Api,
    network::{
      TransportGroup, WsParams,
      transport::{
        ReceivingTransport, SendingTransport, Transport, log_generic_res,
        wtx_ws::{send_bytes, send_pkg},
      },
    },
    pkg::{Package, PkgsAux},
  },
  collections::VectorUsize,
  misc::LeaseMut,
  net::Stream,
  tls::TlsCtx,
  web_socket::{
    Frame, WebSocket, WebSocketPayloadOrigin,
    web_socket_compression::NegotiatedWebSocketCompressionParams,
  },
};

impl<NC, S, TCX, TP> ReceivingTransport<TP> for WebSocket<NC, S, TCX, true>
where
  NC: NegotiatedWebSocketCompressionParams,
  S: Stream,
  TCX: TlsCtx,
{
  #[inline]
  async fn recv<A, DRSR>(
    &mut self,
    pkgs_aux: &mut PkgsAux<A, DRSR, TP>,
    _: Self::ReqId,
  ) -> Result<(), A::Error>
  where
    A: Api,
  {
    pkgs_aux.bytes_buffer.clear();
    let wpo = WebSocketPayloadOrigin::Consistent;
    let _frame = self.read_frame(&mut pkgs_aux.bytes_buffer, wpo).await?;
    log_generic_res(&pkgs_aux.bytes_buffer, pkgs_aux.log_data, TransportGroup::WebSocket);
    Ok(())
  }
}

impl<NC, S, TCX, TP> SendingTransport<TP> for WebSocket<NC, S, TCX, true>
where
  NC: NegotiatedWebSocketCompressionParams,
  S: Stream,
  TCX: TlsCtx,
  TP: LeaseMut<WsParams>,
{
  #[inline]
  async fn send_bytes<A, DRSR>(
    &mut self,
    bytes: Option<&[u8]>,
    pkgs_aux: &mut PkgsAux<A, DRSR, TP>,
  ) -> Result<(), A::Error>
  where
    A: Api,
  {
    send_bytes(bytes, pkgs_aux, self, cb).await
  }

  #[inline]
  async fn send_pkg<A, DRSR, P>(
    &mut self,
    pkg: &mut P,
    pkgs_aux: &mut PkgsAux<A, DRSR, TP>,
  ) -> Result<(), A::Error>
  where
    A: Api,
    P: Package<A, DRSR, Self::Inner, TP>,
  {
    send_pkg(pkg, pkgs_aux, self, cb).await
  }
}

impl<NC, S, TCX, TP> Transport<TP> for WebSocket<NC, S, TCX, true>
where
  NC: NegotiatedWebSocketCompressionParams,
  S: Stream,
  TCX: TlsCtx,
{
  const GROUP: TransportGroup = TransportGroup::WebSocket;
  type Inner = Self;
  type ReqId = ();
}

async fn cb<NC, S, TCX>(
  frame: Frame<&mut VectorUsize<u8>>,
  trans: &mut WebSocket<NC, S, TCX, true>,
) -> crate::Result<()>
where
  NC: NegotiatedWebSocketCompressionParams,
  S: Stream,
  TCX: TlsCtx,
{
  trans.write_frame(frame).await?;
  Ok(())
}
