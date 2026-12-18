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
  + TryInto<u8>
  + WrappingNum
{
  /// Unsigned absolute-value.
  type UnsignedAbs: UnsignedInteger;

  /// Absolute value as an unsigned value.
  fn unsigned_abs(self) -> Self::UnsignedAbs;
}
