/// Number length in bits
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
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
  /// 256 bits
  B256,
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

  /// Returns `true` if this instance is [`Self::B256`].
  #[inline]
  pub const fn is_b256(&self) -> bool {
    matches!(self, Self::B256)
  }

  /// Returns `true` if this instance is grater than 32 bits.
  #[inline]
  pub const fn is_greater_than_32_bits(&self) -> bool {
    matches!(self, Self::B64 | Self::B128 | Self::B256)
  }

  // FIXME(STABLE): Constant PartialEq
  pub(crate) const fn variant(self) -> u8 {
    match self {
      NumLen::B8 => 0,
      NumLen::B16 => 1,
      NumLen::B32 => 2,
      NumLen::B64 => 3,
      NumLen::B128 => 4,
      NumLen::B256 => 5,
    }
  }
}
