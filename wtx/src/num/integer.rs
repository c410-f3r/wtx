use crate::num::{OverflowingNum, SaturatingNum, TryingNum, UnsignedInteger, WrappingNum};
use core::ops::BitAnd;

/// Generic integer
pub trait Integer:
  BitAnd<Output = Self>
  + Eq
  + Ord
  + OverflowingNum
  + SaturatingNum
  + Sized
  + TryingNum
  + TryFrom<i8, Error: Into<crate::Error>>
  + TryFrom<i16, Error: Into<crate::Error>>
  + TryFrom<i32, Error: Into<crate::Error>>
  + TryFrom<i64, Error: Into<crate::Error>>
  + TryFrom<u8, Error: Into<crate::Error>>
  + TryFrom<u16, Error: Into<crate::Error>>
  + TryFrom<u32, Error: Into<crate::Error>>
  + TryFrom<u64, Error: Into<crate::Error>>
  + TryInto<i8, Error: Into<crate::Error>>
  + TryInto<i16, Error: Into<crate::Error>>
  + TryInto<i32, Error: Into<crate::Error>>
  + TryInto<i64, Error: Into<crate::Error>>
  + TryInto<u8, Error: Into<crate::Error>>
  + TryInto<u16, Error: Into<crate::Error>>
  + TryInto<u32, Error: Into<crate::Error>>
  + TryInto<u64, Error: Into<crate::Error>>
  + WrappingNum
{
  /// Minimum allowed value represented as an `i128`.
  const MIN_I128: i128;
  /// Maximum allowed value represented as an `u128`.
  const MAX_U128: u128;

  /// Unsigned absolute-value.
  type UnsignedAbs: UnsignedInteger;

  /// Absolute value as an unsigned type.
  fn unsigned_abs(self) -> Self::UnsignedAbs;
}
