//! Fixed decimal numbers

#![expect(clippy::should_implement_trait, reason = "operators are ambiguous thanks to integers")]

mod fixed_decimal_storage;
mod i_ppm32;
mod multipliers;
mod types;

use crate::{
  codec::nstr::{NStr64, NStrBuilder},
  misc::AsciiGraphic,
};
use core::fmt::{Display, Formatter};
pub use fixed_decimal_storage::FixedDecimalStorage;
pub use i_ppm32::IPpm32;
pub use types::*;

const MAX_DECIMALS: usize = 9; // ppt

/// A generic number where the decimals are represented by `N`, the underlying capacity is
/// described by `T` and the values are formatted using the base-10 system.
#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct FixedDecimal<T, const N: usize>(T);

impl<T, const N: usize> FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  /// Instance with the minimum allowed value.
  pub const MIN: Self = Self(T::MIN);
  /// Instance with the maximum allowed value.
  pub const MAX: Self = Self(T::MAX);
  /// Instance with a zero
  pub const ZERO: Self = Self(T::ZERO);

  /// From a basis point expressed as `i16`.
  ///
  /// For example, 1bps becomes `0.0001`.
  #[inline]
  pub fn from_bps_i16(value: i16) -> Self
  where
    T: From<i32>,
  {
    const {
      assert!(i16::MIN_I64.checked_mul(Self::MULTIPLIER_BPS_I64).unwrap() >= T::MIN_I64);
      assert!(i16::MAX_U64.checked_mul(Self::MULTIPLIER_BPS_U64).unwrap() <= T::MAX_U64);
    }
    Self(T::from(i32::from(value)).wrapping_mul(T::from(Self::MULTIPLIER_BPS_I32)))
  }

  /// From a basis point expressed as `u16`.
  ///
  /// For example, 1bps becomes `0.0001`.
  #[inline]
  pub fn from_bps_u16(value: u16) -> Self
  where
    T: From<u32>,
  {
    const {
      assert!(u16::MIN_I64.checked_mul(Self::MULTIPLIER_BPS_I64).unwrap() >= T::MIN_I64);
      assert!(u16::MAX_U64.checked_mul(Self::MULTIPLIER_BPS_U64).unwrap() <= T::MAX_U64);
    }
    Self(T::from(u32::from(value)).wrapping_mul(T::from(Self::MULTIPLIER_BPS_U32)))
  }

  /// From the significant digits.
  ///
  /// Since [`FixedDecimal`] stores decimals at compile time, mantissa is also the inner value or
  /// backing capacity primitive.
  #[inline]
  pub const fn from_mantissa(value: T) -> Self {
    Self(value)
  }

  /// From a percentage expressed as `u8`.
  ///
  /// For example, 1% becomes `0.01`.
  #[inline]
  pub fn from_pct_u8(value: u8) -> Self
  where
    T: From<u32>,
  {
    const {
      assert!(u8::MIN_I64.checked_mul(Self::MULTIPLIER_PCT_I64).unwrap() >= T::MIN_I64);
      assert!(u8::MAX_U64.checked_mul(Self::MULTIPLIER_PCT_U64).unwrap() <= T::MAX_U64);
    };
    Self(T::from(u32::from(value)).wrapping_mul(T::from(Self::MULTIPLIER_PCT_U32)))
  }

  /// From a percentage expressed as `i16`.
  ///
  /// For example, 1% becomes `0.01`.
  #[inline]
  pub fn from_pct_i16(value: i16) -> Self
  where
    T: From<i32>,
  {
    const {
      assert!(i16::MIN_I64.checked_mul(Self::MULTIPLIER_PCT_I64).unwrap() >= T::MIN_I64);
      assert!(i16::MAX_U64.checked_mul(Self::MULTIPLIER_PCT_U64).unwrap() <= T::MAX_U64);
    }
    Self(T::from(i32::from(value)).wrapping_mul(T::from(Self::MULTIPLIER_PCT_I32)))
  }

  /// Fallible addition operation.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn add(self, rhs: Self) -> crate::Result<Self> {
    Ok(Self(self.0.try_add(rhs.0)?))
  }

  /// Significant digits.
  ///
  /// Since [`FixedDecimal`] stores decimals at compile time, mantissa is also the inner value or
  /// backing capacity primitive.
  #[inline]
  pub fn mantissa(self) -> T {
    self.0
  }

  /// Fallible subtraction operation.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn sub(self, rhs: Self) -> crate::Result<Self> {
    Ok(Self(self.0.try_sub(rhs.0)?))
  }

  /// Fallible remainder operation.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn rem(self, rhs: Self) -> crate::Result<Self> {
    Ok(Self(self.0.try_rem(rhs.0)?))
  }

  /// Represents the fractional portion of this instance.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn fract(self) -> Self {
    Self(self.0.try_rem(Self::multiplier()).unwrap_or_default())
  }

  /// Numeric string
  #[inline]
  pub fn nstr(self) -> NStr64 {
    NStrBuilder::new().sep(AsciiGraphic::DOT, N.try_into().unwrap_or_default()).build(self.0)
  }

  /// Returns the integer part of this instance.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn trunc(self) -> Self {
    let fract = self.fract();
    Self(self.0.try_sub(fract.0).unwrap_or_default())
  }
}

impl<T, const N: usize> Display for FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&self.nstr())
  }
}

#[cfg(test)]
mod tests {
  use crate::fixed_decimal::FixedDecimal;

  #[test]
  fn add() {
    let lhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    let rhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    assert_eq!(lhs.add(rhs).unwrap().nstr(), "4.20");
  }

  #[test]
  fn fract() {
    let num = FixedDecimal::<u16, 2>::from_mantissa(210);
    assert_eq!(num.fract().nstr(), "0.10");
  }

  #[test]
  fn nstr() {
    let num = FixedDecimal::<u16, 2>(210);
    assert_eq!(num.trunc().nstr(), "2.00");
  }

  #[test]
  fn rem() {
    let lhs = FixedDecimal::<u16, 2>::from_mantissa(230);
    let rhs = FixedDecimal::<u16, 2>::from_mantissa(100);
    assert_eq!(lhs.rem(rhs).unwrap().nstr(), "0.30");
  }

  #[test]
  fn sub() {
    let lhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    let rhs = FixedDecimal::<u16, 2>::from_mantissa(20);
    assert_eq!(lhs.sub(rhs).unwrap().nstr(), "1.90");
  }

  #[test]
  fn trunc() {
    let num = FixedDecimal::<u16, 2>(210);
    assert_eq!(num.trunc().nstr(), "2.00");
  }
}
