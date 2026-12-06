use crate::{
  collections::ArrayVectorCopy,
  web_socket::web_socket_compression::{WebSocketCompression, WebSocketDecompression},
};

/// Final compression parameters defined after a handshake.
pub trait NegotiatedWebSocketCompressionParams:
  WebSocketCompression + WebSocketDecompression
{
  /// See [`WebSocketCompression`].
  type Compression: WebSocketCompression;
  /// See [`WebSocketDecompression`].
  type Decompression: WebSocketDecompression;

  /// Splits itself.
  fn into_split(self) -> (Self::Compression, Self::Decompression);

  /// Response headers
  fn res_headers(&self) -> ArrayVectorCopy<u8, 160>;

  /// Rsv1 bit
  fn rsv1(&self) -> u8;
}

impl NegotiatedWebSocketCompressionParams for () {
  type Compression = ();
  type Decompression = ();

  #[inline]
  fn into_split(self) -> (Self::Compression, Self::Decompression) {
    ((), ())
  }

  #[inline]
  fn res_headers(&self) -> ArrayVectorCopy<u8, 160> {
    ArrayVectorCopy::new()
  }

  #[inline]
  fn rsv1(&self) -> u8 {
    0
  }
}

impl<T> NegotiatedWebSocketCompressionParams for Option<T>
where
  T: NegotiatedWebSocketCompressionParams,
{
  type Compression = Option<T::Compression>;
  type Decompression = Option<T::Decompression>;

  #[inline]
  fn into_split(self) -> (Self::Compression, Self::Decompression) {
    match self {
      Some(el) => {
        let (compression, decompression) = el.into_split();
        (Some(compression), Some(decompression))
      }
      None => (None, None),
    }
  }

  #[inline]
  fn res_headers(&self) -> ArrayVectorCopy<u8, 160> {
    match self {
      Some(el) => el.res_headers(),
      None => ArrayVectorCopy::new(),
    }
  }

  #[inline]
  fn rsv1(&self) -> u8 {
    match self {
      Some(el) => el.rsv1(),
      None => ().rsv1(),
    }
  }
}
