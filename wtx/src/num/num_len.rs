/// Number length in bits
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumLen {
  /// 8 bits
  B8,
  /// 16 bits
  B16,
  /// 32 bits
  B32,
  /// 64 bits
  B64,
  /// 128 bits
  B128,
}

impl NumLen {
  /// Returns `true` if this instance is [`Self::B8`].
  #[inline]
  pub const fn is_b8(&self) -> bool {
    matches!(self, Self::B8)
  }

  /// Returns `true` if this instance is [`Self::B16`].
  #[inline]
  pub const fn is_b16(&self) -> bool {
    matches!(self, Self::B16)
  }

  /// Returns `true` if this instance is [`Self::B32`].
  #[inline]
  pub const fn is_b32(&self) -> bool {
    matches!(self, Self::B32)
  }

  /// Returns `true` if this instance is [`Self::B64`].
  #[inline]
  pub const fn is_b64(&self) -> bool {
    matches!(self, Self::B64)
  }

  /// Returns `true` if this instance is [`Self::B128`].
  #[inline]
  pub const fn is_b128(&self) -> bool {
    matches!(self, Self::B128)
  }
}
