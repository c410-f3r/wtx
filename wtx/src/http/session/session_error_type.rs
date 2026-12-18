/// Reasons that can invalidate a session.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionErrorType {
  /// Authentic but the session is no longer valid anywhere.
  Expired,
  /// Could not be decrypted.
  Invalid,
  /// Authentic but the session does not match stored parameters.
  Revoked,
}

impl SessionErrorType {
  #[cfg(feature = "http2-server-framework")]
  #[inline]
  pub(crate) const fn as_str(self) -> &'static str {
    match self {
      Self::Expired => "expired",
      Self::Invalid => "invalid",
      Self::Revoked => "revoked",
    }
  }
}
