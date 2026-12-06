use crate::{
  collections::ArrayVectorCopy, http::GenericHeader,
  web_socket::web_socket_compression::NegotiatedWebSocketCompressionParams,
};

/// Initial compression parameters defined before a handshake.
pub trait WebSocketCompressionParams<const IS_CLIENT: bool> {
  /// See [`NegotiatedWebSocketCompressionParams`].
  type NegotiatedCompressionParams: NegotiatedWebSocketCompressionParams;

  /// Manages the defined parameters with the received parameters to decide which
  /// parameters will be settled.
  fn negotiate(
    self,
    headers: impl Iterator<Item = impl GenericHeader>,
  ) -> crate::Result<Self::NegotiatedCompressionParams>;

  /// Requests headers bytes that will be sent to the server.
  fn req_headers(&self) -> ArrayVectorCopy<u8, 160>;
}

impl<const IS_CLIENT: bool> WebSocketCompressionParams<IS_CLIENT> for () {
  type NegotiatedCompressionParams = ();

  #[inline]
  fn negotiate(
    self,
    _: impl Iterator<Item = impl GenericHeader>,
  ) -> crate::Result<Self::NegotiatedCompressionParams> {
    Ok(())
  }

  #[inline]
  fn req_headers(&self) -> ArrayVectorCopy<u8, 160> {
    ArrayVectorCopy::new()
  }
}
