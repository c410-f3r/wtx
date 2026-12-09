use crate::{
  collections::{TryExtend, VectorUsize},
  misc::{Lease, LeaseMut},
  tls::CipherSuite,
};

/// Struct used to represent decoded elements.
#[derive(Debug, PartialEq)]
pub(crate) struct TlsDecodeWrapper<'de> {
  bytes: &'de [u8],
  cipher_suite: CipherSuite,
  is_first_server_hello: bool,
  is_hello_retry_request: bool,
  is_x509: bool,
}

impl<'de> TlsDecodeWrapper<'de> {
  pub(crate) fn from_bytes(bytes: &'de [u8]) -> Self {
    Self {
      bytes,
      cipher_suite: CipherSuite::default(),
      is_first_server_hello: true,
      is_hello_retry_request: false,
      is_x509: false,
    }
  }

  #[inline]
  pub(crate) const fn bytes(&self) -> &'de [u8] {
    self.bytes
  }

  #[inline]
  pub(crate) const fn bytes_mut(&mut self) -> &mut &'de [u8] {
    &mut self.bytes
  }

  #[inline]
  pub(crate) const fn cipher_suite(&self) -> CipherSuite {
    self.cipher_suite
  }

  #[inline]
  pub(crate) const fn cipher_suite_mut(&mut self) -> &mut CipherSuite {
    &mut self.cipher_suite
  }

  #[inline]
  pub(crate) const fn is_first_server_hello(&self) -> bool {
    self.is_first_server_hello
  }

  #[inline]
  pub(crate) const fn is_first_server_hello_mut(&mut self) -> &mut bool {
    &mut self.is_first_server_hello
  }

  #[inline]
  pub(crate) const fn is_hello_retry_request(&self) -> bool {
    self.is_hello_retry_request
  }

  #[inline]
  pub(crate) const fn is_hello_retry_request_mut(&mut self) -> &mut bool {
    &mut self.is_hello_retry_request
  }
}

impl Lease<[u8]> for TlsDecodeWrapper<'_> {
  #[inline]
  fn lease(&self) -> &[u8] {
    self.bytes
  }
}

/// Struct used for encoding TLS elements.
#[derive(Debug)]
pub(crate) struct TlsEncodeWrapper<'any> {
  buffer: &'any mut VectorUsize<u8>,
  is_hello_retry_request: bool,
}

impl<'any> TlsEncodeWrapper<'any> {
  pub(crate) const fn from_buffer(buffer: &'any mut VectorUsize<u8>) -> Self {
    Self { buffer, is_hello_retry_request: false }
  }

  #[inline]
  pub(crate) const fn buffer(&mut self) -> &mut VectorUsize<u8> {
    self.buffer
  }

  #[inline]
  pub(crate) const fn is_hello_retry_request(&self) -> bool {
    self.is_hello_retry_request
  }

  #[inline]
  pub(crate) const fn is_hello_retry_request_mut(&mut self) -> &mut bool {
    &mut self.is_hello_retry_request
  }
}

impl Lease<[u8]> for TlsEncodeWrapper<'_> {
  #[inline]
  fn lease(&self) -> &[u8] {
    self.buffer
  }
}

impl LeaseMut<[u8]> for TlsEncodeWrapper<'_> {
  #[inline]
  fn lease_mut(&mut self) -> &mut [u8] {
    self.buffer
  }
}

impl<'slice> TryExtend<&'slice [u8]> for TlsEncodeWrapper<'_> {
  #[inline]
  fn try_extend(&mut self, set: &'slice [u8]) -> crate::Result<()> {
    self.buffer.extend_from_copyable_slice(set)?;
    Ok(())
  }
}
