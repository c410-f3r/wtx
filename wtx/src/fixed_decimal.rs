//! Fixed decimal numbers

#![expect(clippy::should_implement_trait, reason = "operators are ambiguous thanks to integers")]

mod codec;
mod fixed_decimal_error;
mod fixed_decimal_storage;
mod multipliers;
mod str;
mod types;

use crate::{
  codec::nstr::{NStr128, NStrBuilder},
  misc::AsciiGraphic,
  num::{I256, Integer, NumError, TryingNum, U256, WideningNum},
  rng::{FromRng, Rng},
};
pub use codec::{FixedDecimalMantissa, FixedDecimalNum, FixedDecimalStr};
use core::{
  cmp::Ordering,
  fmt::{Debug, Display, Formatter},
  str::FromStr,
};
pub use fixed_decimal_error::FixedDecimalError;
pub use fixed_decimal_storage::FixedDecimalStorage;
pub use types::*;

/// The maximum number of decimals for all [`FixedDecimal`] instances.
pub const MAX_DECIMALS: usize = 18;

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

  /// From a basis point.
  ///
  /// For example, 1bps becomes `0.0001`.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Id32_6;
  ///
  /// let value = Id32_6::from_bps(1).unwrap();
  /// assert_eq!(value.mantissa(), 100);
  /// assert_eq!(value.nstr(), "0.0001");
  /// ```
  #[inline]
  pub fn from_bps(value: T) -> crate::Result<Self> {
    const { Self::CHECK }
    Ok(Self(value.try_mul(T::try_from(Self::INTEGER_MULTIPLIER_BPS_U64).map_err(Into::into)?)?))
  }

  /// New instance from the integer part.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let value = Ud16_2::from_integer(2).unwrap();
  /// assert_eq!(value.mantissa(), 200);
  /// assert_eq!(value.nstr(), "2");
  /// ```
  #[inline]
  pub fn from_integer(value: T) -> crate::Result<Self> {
    const { Self::CHECK }
    Ok(Self(value.try_mul(T::try_from(Self::INTEGER_MULTIPLIER_U64).map_err(Into::into)?)?))
  }

  /// New instance from the significant digits.
  ///
  /// Since [`FixedDecimal`] stores decimals at compile time, mantissa is also the inner value or
  /// backing capacity primitive.
  ///
  /// This method can be easily misused even if you know how it works. If possible, use other
  /// constructors like [`Self::from_parts`] or [`Self::from_integer`].
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let value = Ud16_2::from_mantissa(210);
  /// assert_eq!(value.mantissa(), 210);
  /// assert_eq!(value.nstr(), "2.1");
  /// ```
  #[inline]
  pub const fn from_mantissa(value: T) -> Self {
    const { Self::CHECK }
    Self(value)
  }

  /// New instance from the integer part as well as the fraction part.
  ///
  /// Sign (negative or positive) is dictated by the integer part while the sign of the fraction
  /// part is ignored.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::{Ud32_2, Ud32_6};
  ///
  /// let value = Ud32_6::from_parts(12, 34).unwrap();
  /// assert_eq!(value.mantissa(), 12_340_000);
  /// assert_eq!(value.nstr(), "12.34");
  /// assert!(Ud32_2::from_parts(1, 100).is_err());
  /// ```
  #[inline]
  pub fn from_parts(integer: T, fraction: T) -> crate::Result<Self>
  where
    T::Unsigned: FixedDecimalStorage,
  {
    const { Self::CHECK }
    let fraction_unsigned = fraction.unsigned_abs();
    let mut fraction_multiplied = fraction_multiplier::<_, N>(fraction_unsigned)?;
    fraction_multiplied = fraction_unsigned.try_mul(fraction_multiplied)?;
    let mantissa_unsigned = integer
      .unsigned_abs()
      .try_mul(FixedDecimal::<T::Unsigned, N>::integer_multiplier())?
      .try_add(fraction_multiplied)?;
    let mantissa = if integer.is_sign_negative() {
      if mantissa_unsigned == T::MIN.unsigned_abs() {
        T::MIN
      } else {
        let mantissa: T = mantissa_unsigned.try_into().map_err(Into::into)?;
        mantissa.try_neg()?
      }
    } else {
      mantissa_unsigned.try_into().map_err(Into::into)?
    };
    Ok(Self(mantissa))
  }

  /// From a percentage.
  ///
  /// For example, 1% becomes `0.01`.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud32_2;
  ///
  /// let value = Ud32_2::from_pct(1).unwrap();
  /// assert_eq!(value.mantissa(), 1);
  /// assert_eq!(value.nstr(), "0.01");
  /// ```
  #[inline]
  pub fn from_pct(value: T) -> crate::Result<Self> {
    const { Self::CHECK }
    Ok(Self(value.try_mul(T::try_from(Self::INTEGER_MULTIPLIER_PCT_U64).map_err(Into::into)?)?))
  }

  /// Fallible addition operation.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let lhs = Ud16_2::from_parts(2, 10).unwrap();
  /// let rhs = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(lhs.add(rhs).unwrap().nstr(), "4.2");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn add(self, rhs: Self) -> crate::Result<Self> {
    Ok(Self(self.0.try_add(rhs.0)?))
  }

  /// Converts this instance to another type with a different capacity or precision as long
  /// as `T` and `N` can be widened using `U` and `M`.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::{Ud16_1, Ud32_2};
  ///
  /// let value = Ud16_1::from_parts(1, 2).unwrap();
  /// assert_eq!(value.mantissa(), 12);
  /// assert_eq!(value.nstr(), "1.2");
  /// let converted: Ud32_2 = value.convert();
  /// assert_eq!(converted.mantissa(), 120);
  /// assert_eq!(converted.nstr(), "1.2");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn convert<U, const M: usize>(self) -> FixedDecimal<U, M>
  where
    U: FixedDecimalStorage,
  {
    #[expect(
      clippy::as_conversions,
      clippy::cast_possible_truncation,
      reason = "decimals are so small they can be stored in an `u8`"
    )]
    const {
      let _: () = FixedDecimal::<U, M>::CHECK;
      if T::IS_SIGNED {
        assert!(U::IS_SIGNED);
      }
      assert!(U::NUM_LEN.variant() >= T::NUM_LEN.variant());
      assert!(M >= N);
      let exp = M.wrapping_sub(N) as u32;
      let min = T::MIN_I128.checked_mul(10i128.checked_pow(exp).unwrap()).unwrap();
      let max = T::MAX_U128.checked_mul(10u128.checked_pow(exp).unwrap()).unwrap();
      let can_min_converted_num_live_in_rhs_ty = min >= U::MIN_I128;
      let can_max_converted_num_live_in_rhs_ty = max <= U::MAX_U128;
      assert!(can_min_converted_num_live_in_rhs_ty && can_max_converted_num_live_in_rhs_ty);
    };
    self.try_convert::<U, M>().unwrap_or_default()
  }

  /// Fallible division operation.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let lhs = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(lhs.nstr(), "2.1");
  /// let rhs = Ud16_2::from_parts(1, 0).unwrap();
  /// assert_eq!(rhs.nstr(), "1");
  /// assert_eq!(lhs.div(rhs).unwrap().nstr(), "2.1");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn div(self, rhs: Self) -> crate::Result<Self>
  where
    T: WideningNum,
    T::Larger: TryingNum + TryInto<T>,
  {
    const { Self::CHECK }
    let fun = || {
      let integer_multiplier = Self::integer_multiplier();
      if T::NUM_LEN.is_greater_than_32_bits()
        && let (elem, false) = self.0.overflowing_mul(integer_multiplier)
      {
        elem.try_div(rhs.0).ok()
      } else {
        self
          .0
          .larger()
          .try_mul(integer_multiplier.larger())
          .ok()?
          .try_div(rhs.0.larger())
          .ok()?
          .try_into()
          .ok()
      }
    };
    Ok(Self(fun().ok_or(NumError::DivOverflow)?))
  }

  /// Represents the fractional portion of this instance.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let value = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.nstr(), "2.1");
  /// assert_eq!(value.fraction().nstr(), "0.1");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn fraction(self) -> Self {
    Self(self.0.try_rem(Self::integer_multiplier()).unwrap_or_default())
  }

  /// Whether the sign is negative.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Id16_2;
  ///
  /// let value = Id16_2::from_parts(-2, 10).unwrap();
  /// assert_eq!(value.nstr(), "-2.1");
  /// assert!(value.is_sign_negative());
  /// ```
  #[inline]
  pub fn is_sign_negative(self) -> bool {
    self.0.is_sign_negative()
  }

  /// Whether the sign is positive.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Id16_2;
  ///
  /// let value = Id16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.nstr(), "2.1");
  /// assert!(value.is_sign_positive());
  /// ```
  #[inline]
  pub fn is_sign_positive(self) -> bool {
    self.0.is_sign_positive()
  }

  /// Is this instance a `0`?
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let value = Ud16_2::from_parts(0, 1).unwrap();
  /// assert_eq!(value.nstr(), "0.1");
  /// assert!(!value.is_zero());
  /// ```
  #[inline]
  pub fn is_zero(self) -> bool {
    self.0 == T::ZERO
  }

  /// Significant digits.
  ///
  /// Since [`FixedDecimal`] stores decimals at compile time, mantissa is also the inner value or
  /// backing capacity primitive.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let value = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.mantissa(), 210);
  /// assert_eq!(value.nstr(), "2.1");
  /// ```
  #[inline]
  pub fn mantissa(self) -> T {
    self.0
  }

  /// Maximum value allowed for the fractional part, calculated as `10^N - 1`.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::{Id16_2, Ud16_2};
  ///
  /// assert_eq!(Id16_2::max_fraction(), 99);
  /// assert_eq!(Ud16_2::max_fraction(), 99);
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn max_fraction() -> T {
    Self::integer_multiplier().try_sub(T::ONE).unwrap_or_default()
  }

  /// Maximum value allowed for the integer part, calculated as `T::MAX / 10^N`.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::{Id16_2, Ud16_2};
  ///
  /// assert_eq!(Id16_2::max_integer(), 327);
  /// assert_eq!(Ud16_2::max_integer(), 655);
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn max_integer() -> T {
    T::MAX.try_div(Self::integer_multiplier()).unwrap_or_default()
  }

  /// Fallible multiplication operation.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let lhs = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(lhs.nstr(), "2.1");
  /// let rhs = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(rhs.nstr(), "2.1");
  /// assert_eq!(lhs.mul(rhs).unwrap().nstr(), "4.41");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn mul(self, rhs: Self) -> crate::Result<Self>
  where
    T: WideningNum,
    T::Larger: TryingNum + TryInto<T>,
  {
    let fun = || {
      let integer_multiplier = Self::integer_multiplier();
      if T::NUM_LEN.is_greater_than_32_bits()
        && let (elem, false) = self.0.overflowing_mul(rhs.0)
      {
        elem.try_div(integer_multiplier).ok()
      } else {
        self
          .0
          .larger()
          .try_mul(rhs.0.larger())
          .ok()?
          .try_div(integer_multiplier.larger())
          .ok()?
          .try_into()
          .ok()
      }
    };
    Ok(Self(fun().ok_or(NumError::MulOverflow)?))
  }

  /// Sets the sign as negative.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Id16_2;
  ///
  /// let mut value = Id16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.nstr(), "2.1");
  /// value.set_sign_negative();
  /// assert_eq!(value.nstr(), "-2.1");
  /// ```
  #[inline]
  pub fn set_sign_negative(&mut self) {
    if T::IS_SIGNED {
      self.0 = self.0.wrapping_abs().wrapping_neg();
    }
  }

  /// Fallible subtraction operation.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let lhs = Ud16_2::from_parts(2, 10).unwrap();
  /// let rhs = Ud16_2::from_parts(0, 20).unwrap();
  /// assert_eq!(lhs.sub(rhs).unwrap().nstr(), "1.9");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn sub(self, rhs: Self) -> crate::Result<Self> {
    Ok(Self(self.0.try_sub(rhs.0)?))
  }

  /// Fallible remainder operation.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let lhs = Ud16_2::from_parts(2, 30).unwrap();
  /// let rhs = Ud16_2::from_parts(1, 0).unwrap();
  /// assert_eq!(lhs.rem(rhs).unwrap().nstr(), "0.3");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn rem(self, rhs: Self) -> crate::Result<Self> {
    Ok(Self(self.0.try_rem(rhs.0)?))
  }

  /// Numeric string
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// assert_eq!(Ud16_2::from_parts(2, 10).unwrap().nstr(), "2.1");
  /// ```
  //
  // FIXME(STABLE): Use ArrayStr<{ T::STR_CAP + 1}>
  #[inline]
  pub fn nstr(self) -> NStr128 {
    NStrBuilder::new().sep(AsciiGraphic::DOT, N.try_into().unwrap_or_default()).build(self.0)
  }

  /// Lossy conversion to 32bit floating point.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::{Id16_2, Ud16_2};
  ///
  /// let value = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.nstr(), "2.1");
  /// assert_eq!(value.to_f32().unwrap(), 2.1);
  /// let value = Id16_2::from_parts(-2, 10).unwrap();
  /// assert_eq!(value.nstr(), "-2.1");
  /// assert_eq!(value.to_f32().unwrap(), -2.1);
  /// ```
  #[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "integers are lossy converted"
  )]
  #[inline]
  pub fn to_f32(self) -> crate::Result<f32> {
    let unsigned_abs: u128 = self.0.unsigned_abs().try_into().map_err(Into::into)?;
    let scaled = unsigned_abs as f32 / Self::INTEGER_MULTIPLIER_U64 as f32;
    Ok(if self.0.is_sign_negative() { -scaled } else { scaled })
  }

  /// Lossy conversion to 64bit floating point.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::{Id16_2, Ud16_2};
  ///
  /// let value = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.nstr(), "2.1");
  /// assert_eq!(value.to_f64().unwrap(), 2.1);
  /// let value = Id16_2::from_parts(-2, 10).unwrap();
  /// assert_eq!(value.nstr(), "-2.1");
  /// assert_eq!(value.to_f64().unwrap(), -2.1);
  /// ```
  #[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "integers are lossy converted"
  )]
  #[inline]
  pub fn to_f64(self) -> crate::Result<f64> {
    let unsigned_abs: u128 = self.0.unsigned_abs().try_into().map_err(Into::into)?;
    let scaled = unsigned_abs as f64 / Self::INTEGER_MULTIPLIER_U64 as f64;
    Ok(if self.0.is_sign_negative() { -scaled } else { scaled })
  }

  /// Truncate
  ///
  /// Returns the integer part of this instance.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud16_2;
  ///
  /// let value = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.nstr(), "2.1");
  /// assert_eq!(value.trunc().nstr(), "2");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn trunc(self) -> Self {
    let fraction = self.fraction();
    Self(self.0.try_sub(fraction.0).unwrap_or_default())
  }

  /// Truncate decimal points
  ///
  /// Returns the integer part as well as the decimal points up to `M`. If `M` is greater than `N`,
  /// then this operations is a NO-OP.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::Ud32_6;
  ///
  /// let value = Ud32_6::from_parts(2, 345678).unwrap();
  /// assert_eq!(value.nstr(), "2.345678");
  /// assert_eq!(value.trunc_dp::<2>().nstr(), "2.34");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn trunc_dp<const M: usize>(self) -> Self {
    if M >= N {
      return self;
    }
    let exponent = u32::try_from(N.wrapping_sub(M)).unwrap_or_default();
    let factor = pow10::<T>(exponent).unwrap_or_default();
    let fraction = self.0.try_rem(factor).unwrap_or_default();
    Self(self.0.try_sub(fraction).unwrap_or_default())
  }

  /// Tries to convert this instance to another type with a different capacity or precision.
  ///
  /// ```rust
  /// use wtx::fixed_decimal::{Id8_1, Ud32_6};
  ///
  /// let value = Ud32_6::MAX;
  /// assert_eq!(value.mantissa(), 4294967295);
  /// assert_eq!(value.nstr(), "4294.967295");
  /// let converted: wtx::Result<Id8_1> = value.try_convert();
  /// assert!(converted.is_err());
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn try_convert<U, const M: usize>(self) -> crate::Result<FixedDecimal<U, M>>
  where
    U: FixedDecimalStorage,
  {
    let exp_usize = const {
      let _: () = FixedDecimal::<U, M>::CHECK;
      if M >= N { M.wrapping_sub(N) } else { N.wrapping_sub(M) }
    };
    let exp: u32 = exp_usize.try_into()?;
    let mantissa = if T::IS_SIGNED {
      let val: i128 = self.0.try_into().map_err(Into::into)?;
      if val < 0 && !U::IS_SIGNED {
        return Err(FixedDecimalError::UnexpectedSign.into());
      }
      let common = I256::from(val);
      let multiplier = I256::from_low(10).try_pow_u32(exp)?;
      let rescaled = match M.cmp(&N) {
        Ordering::Equal => common,
        Ordering::Greater => common.try_mul(multiplier)?,
        Ordering::Less => common.try_div(multiplier)?,
      };
      if U::IS_SIGNED {
        U::try_from(i128::try_from(rescaled)?).map_err(Into::into)?
      } else {
        U::try_from(u128::try_from(rescaled)?).map_err(Into::into)?
      }
    } else {
      let value: u128 = self.0.try_into().map_err(Into::into)?;
      let common = U256::from(value);
      let multiplier = U256::from_low(10).try_pow_u32(exp)?;
      let rescaled = match M.cmp(&N) {
        Ordering::Equal => common,
        Ordering::Greater => common.try_mul(multiplier)?,
        Ordering::Less => common.try_div(multiplier)?,
      };
      U::try_from(u128::try_from(rescaled)?).map_err(Into::into)?
    };
    Ok(FixedDecimal::from_mantissa(mantissa))
  }
}

#[inline(always)]
pub(crate) fn pow10<T>(exp: u32) -> crate::Result<T>
where
  T: Integer,
{
  match exp {
    0 => Ok(T::ONE),
    1 => Ok(T::TEN),
    2 => Ok(T::ONE_HUNDRED),
    3 => Ok(T::ONE_THOUSAND.ok_or(NumError::PowU32Overflow)?),
    4 => Ok(T::TEN_THOUSAND.ok_or(NumError::PowU32Overflow)?),
    5 => Ok(T::ONE_HUNDRED_THOUSAND.ok_or(NumError::PowU32Overflow)?),
    6 => Ok(T::ONE_MILLION.ok_or(NumError::PowU32Overflow)?),
    7 => Ok(T::TEN_MILLION.ok_or(NumError::PowU32Overflow)?),
    8 => Ok(T::ONE_HUNDRED_MILLION.ok_or(NumError::PowU32Overflow)?),
    9 => Ok(T::ONE_BILLION.ok_or(NumError::PowU32Overflow)?),
    10 => Ok(T::try_from(10_000_000_000u64).map_err(Into::into)?),
    11 => Ok(T::try_from(100_000_000_000u64).map_err(Into::into)?),
    12 => Ok(T::try_from(1_000_000_000_000u64).map_err(Into::into)?),
    13 => Ok(T::try_from(10_000_000_000_000u64).map_err(Into::into)?),
    14 => Ok(T::try_from(100_000_000_000_000u64).map_err(Into::into)?),
    15 => Ok(T::try_from(1_000_000_000_000_000u64).map_err(Into::into)?),
    16 => Ok(T::try_from(10_000_000_000_000_000u64).map_err(Into::into)?),
    17 => Ok(T::try_from(100_000_000_000_000_000u64).map_err(Into::into)?),
    18 => Ok(T::try_from(1_000_000_000_000_000_000u64).map_err(Into::into)?),
    _ => T::TEN.try_pow_u32(exp),
  }
}

#[inline(always)]
fn fraction_multiplier<T, const N: usize>(fraction: T) -> crate::Result<T>
where
  T: FixedDecimalStorage,
{
  let digits = num_digits(fraction);
  let n_t = T::try_from(u8::try_from(N)?).map_err(Into::into)?;
  let exp: u32 = n_t.try_sub(digits)?.try_into().map_err(Into::into)?;
  T::TEN.try_pow_u32(exp)
}

#[inline(always)]
fn num_digits<T>(value: T) -> T
where
  T: FixedDecimalStorage,
{
  value.try_log10().map_or(T::ONE, |elem| elem.wrapping_add(T::ONE))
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
    const { Self::CHECK }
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
  use crate::fixed_decimal::{FixedDecimal, Id16_1, Id32_3, Ud16_2, Ud32_2, Ud32_3};

  #[test]
  fn from_parts() {
    assert_eq!(Ud32_3::from_parts(12, 34).unwrap().nstr(), "12.34");
    assert_eq!(Id32_3::from_parts(-1, 234).unwrap().nstr(), "-1.234");
    assert_eq!(Id32_3::from_parts(-1, -234).unwrap().nstr(), "-1.234");
    assert_eq!(Id32_3::from_parts(-1, 9).unwrap().nstr(), "-1.9");
    assert_eq!(Id16_1::from_parts(-3276, 8).unwrap().mantissa(), i16::MIN);
    assert!(FixedDecimal::<i16, 1>::from_parts(-3276, 9).is_err());
    assert!(Ud32_2::from_parts(1, 100).is_err());
    assert!(Ud32_2::from_parts(5, 999).is_err());
  }

  #[test]
  fn try_convert() {
    {
      let num = Ud16_2::from_mantissa(120);
      let converted: FixedDecimal<i8, 1> = num.try_convert().unwrap();
      assert_eq!(converted.mantissa(), 12);
      assert_eq!(converted.nstr(), "1.2");
    }
    {
      let num = Ud16_2::from_mantissa(129);
      let converted: FixedDecimal<u16, 1> = num.try_convert().unwrap();
      assert_eq!(converted.mantissa(), 12);
      assert_eq!(converted.nstr(), "1.2");
    }
    {
      let num = FixedDecimal::<i16, 2>::from_mantissa(120);
      let converted: FixedDecimal<u8, 1> = num.try_convert().unwrap();
      assert_eq!(converted.mantissa(), 12);
    }
    {
      let num = FixedDecimal::<i8, 1>::from_mantissa(-1);
      assert!(num.try_convert::<u8, 0>().is_err());
    }
  }
}
