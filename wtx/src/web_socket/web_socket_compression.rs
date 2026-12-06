//! <https://datatracker.ietf.org/doc/html/rfc7692>

mod deflate_config;
mod negotiated_web_socket_compression_params;
mod web_socket_compression_params;
mod web_socket_decompression;
mod window_bits;
#[cfg(feature = "zlib-rs")]
mod zlib_rs;

use crate::codec::Compression;
pub use deflate_config::DeflateConfig;
pub use negotiated_web_socket_compression_params::NegotiatedWebSocketCompressionParams;
pub use web_socket_compression_params::WebSocketCompressionParams;
pub use web_socket_decompression::WebSocketDecompression;
pub use window_bits::WindowBits;
#[cfg(feature = "zlib-rs")]
pub use zlib_rs::{
  NegotiatedZlibRs, NegotiatedZlibRsCompression, NegotiatedZlibRsDecompression, ZlibRs,
};

/// WebSocket Decompression
pub trait WebSocketCompression: Compression {
  /// No Content Takeover
  fn no_context_takeover(&self) -> bool;
}

impl WebSocketCompression for () {
  #[inline]
  fn no_context_takeover(&self) -> bool {
    false
  }
}

impl<T> WebSocketCompression for Option<T>
where
  T: WebSocketCompression,
{
  #[inline]
  fn no_context_takeover(&self) -> bool {
    if let Some(elem) = self { elem.no_context_takeover() } else { false }
  }
}
