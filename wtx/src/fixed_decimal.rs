//! Fixed decimal numbers

#![expect(clippy::should_implement_trait, reason = "operators are ambiguous thanks to integers")]

mod fixed_decimal_error;
mod fixed_decimal_storage;
mod multipliers;
#[cfg(feature = "serde")]
pub mod serde;
mod str;
mod types;

use crate::{
  codec::nstr::{NStr64, NStrBuilder},
  misc::AsciiGraphic,
  num::{ArithmeticError, TryingNum, WideningNum},
  rng::{FromRng, Rng},
};
use core::{
  fmt::{Debug, Display, Formatter},
  str::FromStr,
};
pub use fixed_decimal_error::FixedDecimalError;
pub use fixed_decimal_storage::FixedDecimalStorage;
pub use types::*;

const MAX_DECIMALS: usize = 9;

/// A generic number where the decimals are represented by `N`, the underlying capacity is
/// described by `T` and the values are formatted using the base-10 system.
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct FixedDecimal<T, const N: usize>(T);

impl<T, const N: usize> FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  /// Instance with the minimum allowed value.
  pub const MIN: Self = Self::from_mantissa(T::MIN);
  /// Instance with a zero.
  pub const ZERO: Self = Self::from_mantissa(T::ZERO);
  /// Instance with the maximum allowed value.
  pub const MAX: Self = Self::from_mantissa(T::MAX);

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

  /// New instance from the integer part.
  #[inline]
  pub fn from_integer(value: T) -> crate::Result<Self> {
    Ok(Self(value.try_mul(T::try_from(Self::MULTIPLIER_U64).map_err(Into::into)?)?))
  }

  /// New instance from the significant digits.
  ///
  /// Since [`FixedDecimal`] stores decimals at compile time, mantissa is also the inner value or
  /// backing capacity primitive.
  #[inline]
  pub const fn from_mantissa(value: T) -> Self {
    const { Self::CHECK }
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

  /// Fallible division operation.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn div(self, rhs: Self) -> crate::Result<Self>
  where
    T: WideningNum,
    T::Larger: TryingNum + TryInto<T>,
  {
    let fun = || {
      let lhs_larger = self.0.larger();
      let rhs_larger = rhs.0.larger();
      let multiplier = Self::multiplier().larger();
      lhs_larger.try_mul(multiplier).ok()?.try_div(rhs_larger).ok()?.try_into().ok()
    };
    Ok(Self(fun().ok_or(ArithmeticError::DivOverflow)?))
  }

  /// Whether the sign is negative.
  #[inline]
  pub fn is_sign_negative(self) -> bool {
    self.0.is_sign_negative()
  }

  /// Whether the sign is positive.
  #[inline]
  pub fn is_sign_positive(self) -> bool {
    self.0.is_sign_positive()
  }

  /// Sets the sign as negative.
  #[inline]
  pub fn set_sign_negative(&mut self) {
    if T::IS_SIGNED {
      self.0 = self.0.wrapping_abs().wrapping_neg();
    }
  }

  /// Is this instance a `0`?
  #[inline]
  pub fn is_zero(self) -> bool {
    self.0 == T::ZERO
  }

  /// Significant digits.
  ///
  /// Since [`FixedDecimal`] stores decimals at compile time, mantissa is also the inner value or
  /// backing capacity primitive.
  #[inline]
  pub fn mantissa(self) -> T {
    self.0
  }

  /// Maximum value allowed for the fractional part, calculated as `10^N - 1`.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn max_fraction() -> T {
    Self::multiplier().try_sub(T::ONE).unwrap_or_default()
  }

  /// Maximum value allowed for the integer part, calculated as `T::MAX / 10^N`.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn max_integer() -> T {
    T::MAX.try_div(Self::multiplier()).unwrap_or_default()
  }

  /// Fallible multiplication operation.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn mul(self, rhs: Self) -> crate::Result<Self>
  where
    T: WideningNum,
    T::Larger: TryingNum + TryInto<T>,
  {
    let fun = || {
      let lhs_larger = self.0.larger();
      let rhs_larger = rhs.0.larger();
      let multiplier = Self::multiplier().larger();
      lhs_larger.try_mul(rhs_larger).ok()?.try_div(multiplier).ok()?.try_into().ok()
    };
    Ok(Self(fun().ok_or(ArithmeticError::MulOverflow)?))
  }

  /// Allows the retrieval of [`Self::MULTIPLIER_U64`] through instances.
  #[inline]
  pub fn multiplier_u64(self) -> u64 {
    Self::MULTIPLIER_U64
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
  pub fn fraction(self) -> Self {
    Self(self.0.try_rem(Self::multiplier()).unwrap_or_default())
  }

  /// Numeric string
  //
  // FIXME(STABLE): Use ArrayStr<{ T::STR_CAP + 1}>
  #[inline]
  pub fn nstr(self) -> NStr64 {
    NStrBuilder::new().sep(AsciiGraphic::DOT, N.try_into().unwrap_or_default()).build(self.0)
  }

  /// Lossy conversion to 32bit floating point.
  #[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "integers are lossy converted"
  )]
  #[inline]
  pub fn to_f32(self) -> crate::Result<f32> {
    let unsigned_abs: u64 = self.0.unsigned_abs().try_into().map_err(Into::into)?;
    let scaled = unsigned_abs as f32 / Self::MULTIPLIER_U64 as f32;
    Ok(if self.0.is_sign_negative() { -scaled } else { scaled })
  }

  /// Lossy conversion to 64bit floating point.
  #[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "integers are lossy converted"
  )]
  #[inline]
  pub fn to_f64(self) -> crate::Result<f64> {
    let unsigned_abs: u64 = self.0.unsigned_abs().try_into().map_err(Into::into)?;
    let scaled = unsigned_abs as f64 / Self::MULTIPLIER_U64 as f64;
    Ok(if self.0.is_sign_negative() { -scaled } else { scaled })
  }

  /// Returns the integer part of this instance.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn trunc(self) -> Self {
    let fract = self.fraction();
    Self(self.0.try_sub(fract.0).unwrap_or_default())
  }
}

impl<T, const N: usize> Debug for FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&self.nstr())
  }
}

impl<T, const N: usize> Default for FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn default() -> Self {
    Self::from_mantissa(T::ZERO)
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

impl<RNG, T, const N: usize> FromRng<RNG> for FixedDecimal<T, N>
where
  RNG: Rng,
  T: FixedDecimalStorage + FromRng<RNG>,
{
  #[inline]
  fn from_rng(rng: &mut RNG) -> Self {
    FixedDecimal::from_mantissa(T::from_rng(rng))
  }
}

impl<T, const N: usize> FromStr for FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  type Err = crate::Error;

  #[inline]
  fn from_str(s: &str) -> crate::Result<Self> {
    str::parse_bytes(s.as_bytes())
  }
}

impl<T, const N: usize> TryFrom<&[u8]> for FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &[u8]) -> crate::Result<Self> {
    str::parse_bytes(value)
  }
}

impl<T, const M: usize, const N: usize> TryFrom<&[u8; M]> for FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &[u8; M]) -> crate::Result<Self> {
    str::parse_bytes(value)
  }
}

impl<T, const N: usize> TryFrom<&str> for FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &str) -> crate::Result<Self> {
    str::parse_bytes(value.as_bytes())
  }
}

#[cfg(test)]
mod tests {
  use crate::fixed_decimal::FixedDecimal;

  #[test]
  fn add() {
    let lhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    let rhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    assert_eq!(lhs.add(rhs).unwrap().nstr(), "4.2");
  }

  #[test]
  fn div() {
    let lhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    let rhs = FixedDecimal::<u16, 2>::from_mantissa(100);
    assert_eq!(lhs.div(rhs).unwrap().nstr(), "2.1");
  }

  #[test]
  fn fraction() {
    let num = FixedDecimal::<u16, 2>::from_mantissa(210);
    assert_eq!(num.fraction().nstr(), "0.1");
  }

  #[test]
  fn max_fraction() {
    assert_eq!(FixedDecimal::<i16, 2>::max_fraction(), 99);
    assert_eq!(FixedDecimal::<u16, 2>::max_fraction(), 99);
  }

  #[test]
  fn max_integer() {
    assert_eq!(FixedDecimal::<i16, 2>::max_integer(), 327);
    assert_eq!(FixedDecimal::<u16, 2>::max_integer(), 655);
  }

  #[test]
  fn mul() {
    let lhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    let rhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    assert_eq!(lhs.mul(rhs).unwrap().nstr(), "4.41");
  }

  #[test]
  fn nstr() {
    let num = FixedDecimal::<u16, 2>(210);
    assert_eq!(num.nstr(), "2.1");
  }

  #[test]
  fn to_f32() {
    assert_eq!(FixedDecimal::<u16, 2>::from_mantissa(210).to_f32().unwrap(), 2.1);
    assert_eq!(FixedDecimal::<i16, 2>::from_mantissa(-210).to_f32().unwrap(), -2.1);
  }

  #[test]
  fn to_f64() {
    assert_eq!(FixedDecimal::<u16, 2>::from_mantissa(210).to_f64().unwrap(), 2.1);
    assert_eq!(FixedDecimal::<i16, 2>::from_mantissa(-210).to_f64().unwrap(), -2.1);
  }

  #[test]
  fn rem() {
    let lhs = FixedDecimal::<u16, 2>::from_mantissa(230);
    let rhs = FixedDecimal::<u16, 2>::from_mantissa(100);
    assert_eq!(lhs.rem(rhs).unwrap().nstr(), "0.3");
  }

  #[test]
  fn set_sign_negative() {
    let mut num = FixedDecimal::<i16, 2>::from_mantissa(210);
    num.set_sign_negative();
    assert_eq!(num.mantissa(), -210);
  }

  #[test]
  fn sub() {
    let lhs = FixedDecimal::<u16, 2>::from_mantissa(210);
    let rhs = FixedDecimal::<u16, 2>::from_mantissa(20);
    assert_eq!(lhs.sub(rhs).unwrap().nstr(), "1.9");
  }

  #[test]
  fn trunc() {
    let num = FixedDecimal::<u16, 2>(210);
    assert_eq!(num.trunc().nstr(), "2");
  }
}
