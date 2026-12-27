//! Fixed decimal numbers

mod conversion_traits;
mod num_traits;

mod codec;
mod dec_error;
mod dec_storage;
mod multipliers;
mod rounding_strategy;
mod str;
mod types;

use crate::{
  codec::nstr::{NStr128, NStrBuilder},
  misc::AsciiGraphic,
  num::{I256, Integer, Num as _, NumError, SaturatingNum as _, TryingNum as _, U256},
  rng::{FromRng, Rng},
};
pub use codec::{DecMantissa, DecNum, DecStr};
use core::{
  cmp::Ordering,
  fmt::{Debug, Display, Formatter},
  str::FromStr,
};
pub use dec_error::DecError;
pub use dec_storage::DecStorage;
pub use rounding_strategy::RoundingStrategy;
pub use types::*;

/// The maximum number of decimals for all [`Dec`] instances.
pub const MAX_DECIMALS: usize = 18;

/// A generic number where the decimals are represented by `N`, the underlying capacity is
/// described by `T` and the values are formatted using the base-10 system.
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct Dec<T, const N: usize>(T);

impl<T, const N: usize> Dec<T, N>
where
  T: DecStorage,
{
  /// From a basis point.
  ///
  /// For example, 1bps becomes `0.0001`.
  ///
  /// ```rust
  /// use wtx::num::dec::Id32_6;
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

  /// Creates a new instance from a mantissa with an arbitrary number of decimal points.
  /// ```rust
  /// use wtx::num::dec::Ud16_3;
  ///
  /// let value = Ud16_3::from_irregular_mantissa(123, 2).unwrap();
  /// assert_eq!(value.mantissa(), 1230);
  /// assert_eq!(value.nstr(), "1.23");
  /// ```
  #[inline]
  pub fn from_irregular_mantissa(value: T, dp: usize) -> crate::Result<Self> {
    const { Self::CHECK }
    match dp.cmp(&N) {
      Ordering::Equal => Ok(Self(value)),
      Ordering::Less => Ok(Self(value.try_mul(pow10::<T>(u32::try_from(N.wrapping_sub(dp))?)?)?)),
      Ordering::Greater => {
        let Some(divisor) = u32::try_from(dp.wrapping_sub(N)).ok().and_then(|exp| pow10(exp).ok())
        else {
          return if value == T::ZERO {
            Ok(Self(T::ZERO))
          } else {
            Err(DecError::HasFractions.into())
          };
        };
        if value.try_rem(divisor)? != T::ZERO {
          return Err(DecError::HasFractions.into());
        }
        Ok(Self(value.try_div(divisor)?))
      }
    }
  }

  /// New instance from the significant digits.
  ///
  /// Since [`Dec`] stores decimals at compile time, mantissa is also the inner value or
  /// backing capacity primitive.
  ///
  /// This method can be easily misused even if you know how [`Dec`] works internally. If possible,
  /// use other constructors like [`Self::from_parts`].
  ///
  /// ```rust
  /// use wtx::num::dec::Ud16_2;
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
  /// use wtx::num::dec::{Ud32_2, Ud32_6};
  ///
  /// let value = Ud32_6::from_parts(12, 34).unwrap();
  /// assert_eq!(value.mantissa(), 12_340_000);
  /// assert_eq!(value.nstr(), "12.34");
  /// assert!(Ud32_2::from_parts(1, 100).is_err());
  /// ```
  #[inline]
  pub fn from_parts(integer: T, fraction: T) -> crate::Result<Self>
  where
    T::Unsigned: DecStorage,
  {
    const { Self::CHECK }
    let fraction_unsigned = fraction.unsigned_abs();
    let mut fraction_multiplied = fraction_multiplier::<_, N>(fraction_unsigned)?;
    fraction_multiplied = fraction_unsigned.try_mul(fraction_multiplied)?;
    let mantissa_unsigned = integer
      .unsigned_abs()
      .try_mul(Dec::<T::Unsigned, N>::integer_multiplier())?
      .try_add(fraction_multiplied)?;
    Ok(Self(T::from_parts(integer.is_sign_negative(), mantissa_unsigned)?))
  }

  /// From a percentage.
  ///
  /// For example, 1% becomes `0.01`.
  ///
  /// ```rust
  /// use wtx::num::dec::Ud32_2;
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

  /// Converts this instance to another type with a different capacity or precision as long
  /// as `T` and `N` can be widened using `U` and `M`.
  ///
  /// ```rust
  /// use wtx::num::dec::{Ud16_1, Ud32_2};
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
  pub fn convert<U, const M: usize>(self) -> Dec<U, M>
  where
    U: DecStorage,
  {
    #[expect(
      clippy::as_conversions,
      clippy::cast_possible_truncation,
      reason = "decimals are so small they can be stored in an `u8`"
    )]
    const {
      let _: () = Dec::<U, M>::CHECK;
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

  /// Represents the fractional portion of this instance.
  ///
  /// ```rust
  /// use wtx::num::dec::Ud16_2;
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
  /// use wtx::num::dec::Id16_2;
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
  /// use wtx::num::dec::Id16_2;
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
  /// use wtx::num::dec::Ud16_2;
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
  /// Since [`Dec`] stores decimals at compile time, mantissa is also the inner value or
  /// backing capacity primitive.
  ///
  /// ```rust
  /// use wtx::num::dec::Ud16_2;
  ///
  /// let value = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.mantissa(), 210);
  /// assert_eq!(value.nstr(), "2.1");
  /// ```
  #[inline]
  pub fn mantissa(self) -> T {
    self.0
  }

  /// Integer and fractional mantissas.
  ///
  /// ```rust
  /// use wtx::num::dec::{Id16_2, Ud16_2};
  ///
  /// let value = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.mantissas(), (200, 10));
  /// assert_eq!(value.nstr(), "2.1");
  /// ```
  #[inline]
  pub fn mantissas(self) -> (T, T) {
    let multiplier = Self::integer_multiplier();
    let fraction = self.0.try_rem(multiplier).unwrap_or_default();
    (self.0.try_sub(fraction).unwrap_or_default(), fraction)
  }

  /// Maximum value allowed for the fractional part, calculated as `10^N - 1`.
  ///
  /// ```rust
  /// use wtx::num::dec::{Id16_2, Ud16_2};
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
  /// use wtx::num::dec::{Id16_2, Ud16_2};
  ///
  /// assert_eq!(Id16_2::max_integer(), 327);
  /// assert_eq!(Ud16_2::max_integer(), 655);
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn max_integer() -> T {
    T::MAX.try_div(Self::integer_multiplier()).unwrap_or_default()
  }

  /// Integer and fractional parts.
  ///
  /// The first element is the integer part and the second is the fractional part.
  ///
  /// ```rust
  /// use wtx::num::dec::{Id16_1, Ud16_2};
  ///
  /// let value = Ud16_2::from_parts(2, 10).unwrap();
  /// assert_eq!(value.parts(), (2, 10));
  /// assert_eq!(value.nstr(), "2.1");
  /// ```
  #[inline]
  pub fn parts(self) -> (T, T) {
    let (integer, fraction) = self.mantissas();
    (integer.try_div(Self::integer_multiplier()).unwrap_or_default(), fraction)
  }

  /// Sets the sign as negative.
  ///
  /// ```rust
  /// use wtx::num::dec::Id16_2;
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

  /// Numeric string
  ///
  /// ```rust
  /// use wtx::num::dec::Ud16_2;
  ///
  /// assert_eq!(Ud16_2::from_parts(2, 10).unwrap().nstr(), "2.1");
  /// ```
  //
  // FIXME(STABLE): Use ArrayStr<{ T::STR_CAP + 1}>
  #[inline]
  pub fn nstr(self) -> NStr128 {
    NStrBuilder::new().sep(AsciiGraphic::DOT, N.try_into().unwrap_or_default()).build(self.0)
  }

  /// Returns a new instance with the specified number of decimal points.
  ///
  /// If `dp` is greater than `N`, then this operation is a NO-OP.
  ///
  /// ```rust
  /// use wtx::num::dec::{RoundingStrategy, Ud32_6};
  ///
  /// let value = Ud32_6::from_parts(2, 345678).unwrap();
  /// assert_eq!(value.nstr(), "2.345678");
  /// assert_eq!(value.round_dp(2, RoundingStrategy::Down).nstr(), "2.34");
  /// assert_eq!(value.round_dp(2, RoundingStrategy::Up).nstr(), "2.35");
  /// ```
  ///
  /// If the rounded value exceeds the representable range, then the operation fallbacks to
  /// saturated bounds truncated to `dp` precision.
  ///
  /// ```
  /// use wtx::num::{Num, dec::{Id16_2, RoundingStrategy}};
  ///
  /// let value = Id16_2::MAX;
  /// assert_eq!(value.nstr(), "327.67");
  /// assert_eq!(value.round_dp(0, RoundingStrategy::Up).nstr(), "327");
  /// ```
  ///
  /// It is worth noting that this method is much slower than [`Self::trunc_dp`].
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn round_dp(self, dp: usize, rounding: RoundingStrategy) -> Self {
    if dp >= N {
      return self;
    }
    let exponent = u32::try_from(N.wrapping_sub(dp)).unwrap_or_default();
    let multiplier = pow10::<T::Unsigned>(exponent).unwrap_or_default();
    let abs = self.0.unsigned_abs();
    let mut quotient = abs.try_div(multiplier).unwrap_or_default();
    let remainder = abs.try_rem(multiplier).unwrap_or_default();
    let half = multiplier.try_div(T::Unsigned::TWO).unwrap_or_default();
    let should_increment = match rounding {
      RoundingStrategy::Down => false,
      RoundingStrategy::RoundHalfDown => remainder > half,
      RoundingStrategy::RoundHalfUp => remainder >= half,
      RoundingStrategy::Truncate => return self.trunc_dp(dp),
      RoundingStrategy::Up => remainder != T::Unsigned::ZERO,
    };
    if should_increment {
      quotient = quotient.saturating_add(T::Unsigned::ONE);
    }
    let is_negative = self.0.is_sign_negative();
    let result = quotient
      .try_mul(multiplier)
      .ok()
      .and_then(|value| T::from_parts(is_negative, value).ok())
      .unwrap_or_else(|| {
        Self::from_mantissa(if is_negative { T::MIN } else { T::MAX }).trunc_dp(dp).0
      });
    Self::from_mantissa(result)
  }

  /// Truncate
  ///
  /// Returns the integer part of this instance.
  ///
  /// ```rust
  /// use wtx::num::dec::Ud16_2;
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
  /// Returns the integer part as well as the decimal points up to `dp`. If `dp` is greater than `N`,
  /// then this operations is a NO-OP.
  ///
  /// ```rust
  /// use wtx::num::dec::Ud32_6;
  ///
  /// let value = Ud32_6::from_parts(2, 345678).unwrap();
  /// assert_eq!(value.nstr(), "2.345678");
  /// assert_eq!(value.trunc_dp(2).nstr(), "2.34");
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn trunc_dp(self, dp: usize) -> Self {
    if dp >= N {
      return self;
    }
    let exponent = u32::try_from(N.wrapping_sub(dp)).unwrap_or_default();
    let factor = pow10::<T>(exponent).unwrap_or_default();
    let fraction = self.0.try_rem(factor).unwrap_or_default();
    Self(self.0.try_sub(fraction).unwrap_or_default())
  }

  /// Tries to convert this instance to another type with a different capacity or precision.
  ///
  /// ```rust
  /// use wtx::num::{Num, dec::{Id8_1, Ud32_6}};
  ///
  /// let value = Ud32_6::MAX;
  /// assert_eq!(value.mantissa(), 4294967295);
  /// assert_eq!(value.nstr(), "4294.967295");
  /// let converted: wtx::Result<Id8_1> = value.try_convert();
  /// assert!(converted.is_err());
  /// ```
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn try_convert<U, const M: usize>(self) -> crate::Result<Dec<U, M>>
  where
    U: DecStorage,
  {
    let exp_usize = const {
      let _: () = Dec::<U, M>::CHECK;
      if M >= N { M.wrapping_sub(N) } else { N.wrapping_sub(M) }
    };
    let exp: u32 = exp_usize.try_into()?;
    let mantissa = if T::IS_SIGNED {
      let val: i128 = self.0.try_into().map_err(Into::into)?;
      if val < 0 && !U::IS_SIGNED {
        return Err(DecError::UnexpectedSign.into());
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
    Ok(Dec::from_mantissa(mantissa))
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
  T: DecStorage,
{
  let digits = num_digits(fraction);
  let n_t = T::try_from(u8::try_from(N)?).map_err(Into::into)?;
  let exp: u32 = n_t.try_sub(digits)?.try_into().map_err(Into::into)?;
  pow10::<T>(exp)
}

#[inline(always)]
fn num_digits<T>(value: T) -> T
where
  T: DecStorage,
{
  value.try_log10().map_or(T::ONE, |elem| elem.wrapping_add(T::ONE))
}

impl<T, const N: usize> Debug for Dec<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&self.nstr())
  }
}

impl<T, const N: usize> Default for Dec<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn default() -> Self {
    Self::from_mantissa(T::ZERO)
  }
}

impl<T, const N: usize> Display for Dec<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&self.nstr())
  }
}

impl<RNG, T, const N: usize> FromRng<RNG> for Dec<T, N>
where
  RNG: Rng,
  T: DecStorage + FromRng<RNG>,
{
  #[inline]
  fn from_rng(rng: &mut RNG) -> Self {
    const { Self::CHECK }
    Dec::from_mantissa(T::from_rng(rng))
  }
}

impl<T, const N: usize> FromStr for Dec<T, N>
where
  T: DecStorage,
{
  type Err = crate::Error;

  #[inline]
  fn from_str(s: &str) -> crate::Result<Self> {
    str::parse_bytes(s.as_bytes())
  }
}

impl<T, const N: usize> TryFrom<&[u8]> for Dec<T, N>
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &[u8]) -> crate::Result<Self> {
    str::parse_bytes(value)
  }
}

impl<T, const M: usize, const N: usize> TryFrom<&[u8; M]> for Dec<T, N>
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &[u8; M]) -> crate::Result<Self> {
    str::parse_bytes(value)
  }
}

impl<T, const N: usize> TryFrom<&str> for Dec<T, N>
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &str) -> crate::Result<Self> {
    str::parse_bytes(value.as_bytes())
  }
}

impl<T, const N: usize> TryFrom<f32> for Dec<T, N>
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: f32) -> crate::Result<Self> {
    Self::try_from(f64::from(value))
  }
}

impl<T, const N: usize> TryFrom<f64> for Dec<T, N>
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "bounds are checked and truncations are intentional"
  )]
  #[inline]
  fn try_from(value: f64) -> crate::Result<Self> {
    const { Self::CHECK }
    if !value.is_finite() {
      return Err(DecError::Overflow.into());
    }
    let is_negative = value.is_sign_negative();
    if is_negative && !T::IS_SIGNED {
      return Err(DecError::UnexpectedSign.into());
    }
    let abs = value.abs();
    if abs >= u128::MAX as f64 {
      return Err(DecError::Overflow.into());
    }
    let multiplier = Dec::<T, N>::INTEGER_MULTIPLIER_U64;
    let integer = abs as u128;
    let fraction = ((abs - integer as f64) * multiplier as f64) as u128;
    let mantissa_u128 = integer.try_mul(multiplier.into())?.try_add(fraction)?;
    let unsigned = T::Unsigned::try_from(mantissa_u128).map_err(Into::into)?;
    let mantissa = T::from_parts(is_negative, unsigned).map_err(|_err| DecError::Overflow)?;
    Ok(Self::from_mantissa(mantissa))
  }
}

#[cfg(test)]
mod tests {
  use crate::num::{
    Num,
    dec::{
      Id8_1, Id16_1, Id16_2, Id32_3, RoundingStrategy, Ud8_1, Ud16_1, Ud16_2, Ud32_2, Ud32_3,
      Ud32_6,
    },
  };

  #[test]
  fn from_irregular_mantissa() {
    assert_eq!(Ud16_2::from_irregular_mantissa(1230, 3).unwrap().nstr(), "1.23");
    assert_eq!(Ud16_2::from_irregular_mantissa(123, 1).unwrap().nstr(), "12.3");
    assert_eq!(Ud16_2::from_irregular_mantissa(12, 0).unwrap().mantissa(), 1200);
  }

  #[test]
  fn from_parts() {
    assert_eq!(Ud32_3::from_parts(12, 34).unwrap().nstr(), "12.34");
    assert_eq!(Id32_3::from_parts(-1, 234).unwrap().nstr(), "-1.234");
    assert_eq!(Id32_3::from_parts(-1, -234).unwrap().nstr(), "-1.234");
    assert_eq!(Id32_3::from_parts(-1, 9).unwrap().nstr(), "-1.9");
    assert_eq!(Id16_1::from_parts(-3276, 8).unwrap().mantissa(), i16::MIN);
    assert!(Id16_1::from_parts(-3276, 9).is_err());
    assert!(Ud32_2::from_parts(1, 100).is_err());
    assert!(Ud32_2::from_parts(5, 999).is_err());
  }

  #[test]
  fn round() {
    let positive = Ud32_6::from_parts(2, 345678).unwrap();
    assert_eq!(positive.round_dp(2, RoundingStrategy::Down).nstr(), "2.34");
    assert_eq!(positive.round_dp(2, RoundingStrategy::Up).nstr(), "2.35");
    assert_eq!(positive.round_dp(2, RoundingStrategy::RoundHalfDown).nstr(), "2.35");
    assert_eq!(positive.round_dp(2, RoundingStrategy::RoundHalfUp).nstr(), "2.35");
    assert_eq!(positive.round_dp(6, RoundingStrategy::Up), positive);
    assert_eq!(positive.round_dp(7, RoundingStrategy::Down), positive);

    let equal = Id32_3::from_parts(-2, 345).unwrap();
    assert_eq!(equal.round_dp(2, RoundingStrategy::Down).nstr(), "-2.34");
    assert_eq!(equal.round_dp(2, RoundingStrategy::Up).nstr(), "-2.35");
    assert_eq!(equal.round_dp(2, RoundingStrategy::RoundHalfDown).nstr(), "-2.34");
    assert_eq!(equal.round_dp(2, RoundingStrategy::RoundHalfUp).nstr(), "-2.35");

    let negative = Id32_3::from_parts(-2, 341).unwrap();
    assert_eq!(negative.round_dp(2, RoundingStrategy::Down).nstr(), "-2.34");
    assert_eq!(negative.round_dp(2, RoundingStrategy::RoundHalfUp).nstr(), "-2.34");
    assert_eq!(negative.round_dp(0, RoundingStrategy::Up).nstr(), "-3");

    assert_eq!(Id16_2::MAX.round_dp(0, RoundingStrategy::Up).nstr(), "327");
    assert_eq!(Id16_2::MAX.round_dp(1, RoundingStrategy::Up).nstr(), "327.6");
    assert_eq!(Ud16_2::MAX.round_dp(0, RoundingStrategy::Up).nstr(), "655");
    assert_eq!(Id16_2::MIN.round_dp(0, RoundingStrategy::Down).nstr(), "-327");
    assert_eq!(Id16_2::MIN.round_dp(0, RoundingStrategy::Up).nstr(), "-327");
  }

  #[test]
  fn try_convert() {
    {
      let num = Ud16_2::from_mantissa(120);
      let converted: Id8_1 = num.try_convert().unwrap();
      assert_eq!(converted.mantissa(), 12);
      assert_eq!(converted.nstr(), "1.2");
    }
    {
      let num = Ud16_2::from_mantissa(129);
      let converted: Ud16_1 = num.try_convert().unwrap();
      assert_eq!(converted.mantissa(), 12);
      assert_eq!(converted.nstr(), "1.2");
    }
    {
      let num = Id16_2::from_mantissa(120);
      let converted: Ud8_1 = num.try_convert().unwrap();
      assert_eq!(converted.mantissa(), 12);
    }
    {
      let num = Id8_1::from_mantissa(-1);
      assert!(num.try_convert::<u8, 0>().is_err());
    }
  }
}
