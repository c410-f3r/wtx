use crate::{
  codec::nstr::nstr256,
  num::{
    Integer, Num, NumError, NumLen, OverflowingNum, SaturatingNum, TryingNum, UnsignedInteger,
    Usize, WrappingNum,
    wide256::{self, Limbs},
  },
};
use core::{
  fmt::{Debug, Display, Formatter},
  hint::cold_path,
  ops::BitAnd,
};

/// Unsigned big-endian 256 bit integer type.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct U256 {
  /// High
  high: u128,
  /// Low
  low: u128,
}

impl U256 {
  /// The minimum representable `U256` value.
  pub const MIN: U256 = U256::new(u128::MIN, u128::MIN);
  /// The value `0` represented as an `U256`.
  pub const ZERO: U256 = U256::from_low(0);
  /// The value `1` represented as an `U256`.
  pub const ONE: U256 = U256::from_low(1);
  /// The maximum representable `U256` value.
  pub const MAX: U256 = U256::new(u128::MAX, u128::MAX);

  /// New instance with the provided raw data.
  #[inline]
  pub const fn new(high: u128, low: u128) -> Self {
    Self { high, low }
  }

  /// New instance from the low bits
  #[inline]
  pub const fn from_low(low: u128) -> Self {
    Self { high: 0, low }
  }

  #[inline(always)]
  pub(crate) const fn high(self) -> u128 {
    self.high
  }

  #[inline(always)]
  pub(crate) const fn low(self) -> u128 {
    self.low
  }

  #[inline(always)]
  const fn from_limbs(limbs: Limbs) -> Self {
    Self::new(limbs.0, limbs.1)
  }

  #[inline(always)]
  const fn limbs(self) -> Limbs {
    (self.high, self.low)
  }
}

impl Integer for U256 {
  const MIN_I128: i128 = 0;
  const MAX_U128: u128 = u128::MAX;

  type Unsigned = Self;

  #[inline]
  fn from_parts(is_negative: bool, value: Self::Unsigned) -> crate::Result<Self> {
    if is_negative && value != Self::ZERO {
      cold_path();
      Err(NumError::InvalidIntegerParts.into())
    } else {
      Ok(value)
    }
  }

  #[inline]
  fn cast_unsigned(self) -> Self::Unsigned {
    self
  }

  #[inline]
  fn try_neg(self) -> crate::Result<Self> {
    if self == Self::ZERO { Ok(self) } else { Err(NumError::NegOverflow.into()) }
  }

  #[inline]
  fn unsigned_abs(self) -> Self::Unsigned {
    self
  }
}

impl Num for U256 {
  const MIN: Self = U256::MIN;
  const ZERO: Self = U256::ZERO;
  const ONE: Self = U256::ONE;
  const TWO: Self = U256::from_low(2);
  const THREE: Self = U256::from_low(3);
  const FOUR: Self = U256::from_low(4);
  const FIVE: Self = U256::from_low(5);
  const SIX: Self = U256::from_low(6);
  const SEVEN: Self = U256::from_low(7);
  const EIGHT: Self = U256::from_low(8);
  const NINE: Self = U256::from_low(9);
  const TEN: Self = U256::from_low(10);
  const ONE_HUNDRED: Self = U256::from_low(100);
  const ONE_THOUSAND: Option<Self> = Some(U256::from_low(1_000));
  const TEN_THOUSAND: Option<Self> = Some(U256::from_low(10_000));
  const ONE_HUNDRED_THOUSAND: Option<Self> = Some(U256::from_low(100_000));
  const ONE_MILLION: Option<Self> = Some(U256::from_low(1_000_000));
  const TEN_MILLION: Option<Self> = Some(U256::from_low(10_000_000));
  const ONE_HUNDRED_MILLION: Option<Self> = Some(U256::from_low(100_000_000));
  const ONE_BILLION: Option<Self> = Some(U256::from_low(1_000_000_000));
  const MAX: Self = U256::MAX;

  const BITS_LEN: u16 = 256;
  const BYTES_LEN: u8 = 32;
  const IS_SIGNED: bool = false;
  const NUM_LEN: NumLen = NumLen::B256;
  const STR_CAP: usize = 78;

  type Array = [u8; 32];

  #[inline]
  fn from_le_bytes(array: Self::Array) -> Self {
    Self::from_limbs(wide256::from_le_bytes(array))
  }

  #[inline]
  fn is_sign_negative(self) -> bool {
    false
  }

  #[inline]
  fn is_sign_positive(self) -> bool {
    true
  }

  #[inline]
  fn to_le_bytes(self) -> Self::Array {
    wide256::to_le_bytes(self.limbs())
  }
}

impl OverflowingNum for U256 {
  #[inline]
  fn overflowing_add(self, rhs: Self) -> (Self, bool) {
    let (rslt, overflow) = wide256::overflowing_add(self.limbs(), rhs.limbs());
    (Self::from_limbs(rslt), overflow)
  }

  #[inline]
  fn overflowing_mul(self, rhs: Self) -> (Self, bool) {
    let (rslt, overflow) = wide256::overflowing_mul(self.limbs(), rhs.limbs());
    (Self::from_limbs(rslt), overflow)
  }

  #[inline]
  fn overflowing_sub(self, rhs: Self) -> (Self, bool) {
    let (rslt, underflow) = wide256::overflowing_sub(self.limbs(), rhs.limbs());
    (Self::from_limbs(rslt), underflow)
  }
}

impl SaturatingNum for U256 {
  #[inline]
  fn saturating_add(self, rhs: Self) -> Self {
    let (rslt, overflow) = self.overflowing_add(rhs);
    if overflow { Self::MAX } else { rslt }
  }

  #[inline]
  fn saturating_mul(self, rhs: Self) -> Self {
    let (rslt, overflow) = self.overflowing_mul(rhs);
    if overflow { Self::MAX } else { rslt }
  }

  #[inline]
  fn saturating_sub(self, rhs: Self) -> Self {
    let (rslt, underflow) = self.overflowing_sub(rhs);
    if underflow { Self::ZERO } else { rslt }
  }
}

impl TryingNum for U256 {
  #[inline]
  fn try_add(&self, rhs: Self) -> crate::Result<Self> {
    let (rslt, overflow) = self.overflowing_add(rhs);
    if overflow {
      return Err(NumError::AddOverflow.into());
    }
    Ok(rslt)
  }

  #[inline]
  fn try_div(&self, rhs: Self) -> crate::Result<Self> {
    let (quotient, _) = wide256::div_rem(self.limbs(), rhs.limbs()).ok_or(NumError::DivOverflow)?;
    Ok(Self::from_limbs(quotient))
  }

  #[inline]
  fn try_log10(&self) -> crate::Result<Self> {
    let log = wide256::log10(self.limbs()).ok_or(NumError::Log10Overflow)?;
    Ok(Self::from_low(u128::from(log)))
  }

  #[inline]
  fn try_mul(&self, rhs: Self) -> crate::Result<Self> {
    let (rslt, overflow) = self.overflowing_mul(rhs);
    if overflow {
      return Err(NumError::MulOverflow.into());
    }
    Ok(rslt)
  }

  #[inline]
  fn try_pow_i32(&self, exp: i32) -> crate::Result<Self> {
    let exp_i32 = u32::try_from(exp).map_err(|_err| NumError::PowI32Overflow)?;
    Ok(self.try_pow_u32(exp_i32).map_err(|_err| NumError::PowI32Overflow)?)
  }

  #[inline]
  fn try_pow_u32(&self, exp: u32) -> crate::Result<Self> {
    wide256::pow_u32(*self, exp, NumError::PowU32Overflow)
  }

  #[inline]
  fn try_rem(&self, rhs: Self) -> crate::Result<Self> {
    let (_, rem) = wide256::div_rem(self.limbs(), rhs.limbs()).ok_or(NumError::RemOverflow)?;
    Ok(Self::from_limbs(rem))
  }

  #[inline]
  fn try_sqrt(&self) -> crate::Result<Self> {
    if self.high == 0 {
      return Ok(Self::from_low(self.low.isqrt()));
    }
    let mut low = 0u128;
    let mut high = u128::MAX;
    while low < high {
      let diff = high.wrapping_sub(low);
      let mid = low.wrapping_add(diff / 2).wrapping_add(diff % 2);
      let mid_u256 = Self::from_low(mid);
      let (sq, overflow) = mid_u256.overflowing_mul(mid_u256);
      if !overflow && sq <= *self {
        low = mid;
      } else {
        high = mid.wrapping_sub(1);
      }
    }
    Ok(Self::from_low(low))
  }

  #[inline]
  fn try_sub(&self, rhs: Self) -> crate::Result<Self> {
    let (rslt, overflow) = self.overflowing_sub(rhs);
    if overflow {
      return Err(NumError::SubOverflow.into());
    }
    Ok(rslt)
  }
}

impl UnsignedInteger for U256 {}

impl WrappingNum for U256 {
  #[inline]
  fn wrapping_abs(self) -> Self {
    self
  }

  #[inline]
  fn wrapping_add(self, rhs: Self) -> Self {
    self.overflowing_add(rhs).0
  }

  #[inline]
  fn wrapping_mul(self, rhs: Self) -> Self {
    self.overflowing_mul(rhs).0
  }

  #[inline]
  fn wrapping_neg(self) -> Self {
    Self::from_limbs(wide256::wrapping_neg(self.limbs()))
  }

  #[inline]
  fn wrapping_shl(self, rhs: u32) -> Self {
    Self::from_limbs(wide256::wrapping_shl(self.limbs(), rhs))
  }

  #[inline]
  fn wrapping_shr(self, rhs: u32) -> Self {
    Self::from_limbs(wide256::wrapping_shr(self.limbs(), rhs))
  }

  #[inline]
  fn wrapping_sub(self, rhs: Self) -> Self {
    self.overflowing_sub(rhs).0
  }
}

impl BitAnd for U256 {
  type Output = Self;

  #[inline]
  fn bitand(self, rhs: Self) -> Self::Output {
    Self::new(self.high & rhs.high, self.low & rhs.low)
  }
}

impl Debug for U256 {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&nstr256(*self))
  }
}

impl Display for U256 {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&nstr256(*self))
  }
}

impl From<usize> for U256 {
  #[inline]
  fn from(n: usize) -> Self {
    Usize::from_usize(n).into_u64().into()
  }
}

impl TryFrom<U256> for i128 {
  type Error = crate::Error;

  #[inline]
  fn try_from(from: U256) -> Result<Self, Self::Error> {
    let value = u128::try_from(from)?;
    i128::try_from(value).map_err(|_err| NumError::InvalidU256Conversion.into())
  }
}

impl TryFrom<U256> for u128 {
  type Error = crate::Error;

  #[inline]
  fn try_from(from: U256) -> Result<Self, Self::Error> {
    if from.high == 0 { Ok(from.low) } else { Err(NumError::InvalidU256Conversion.into()) }
  }
}

macro_rules! impl_from_unsigned {
  ($($ty:ty),* $(,)?) => {
    $(
      impl From<$ty> for U256 {
        #[inline]
        fn from(n: $ty) -> Self {
          Self::from_low(u128::from(n))
        }
      }
    )*
  };
}

macro_rules! impl_try_from_signed {
  ($($ty:ty),* $(,)?) => {
    $(
      impl TryFrom<$ty> for U256 {
        type Error = crate::Error;

        #[inline]
        fn try_from(n: $ty) -> Result<Self, Self::Error> {
          u128::try_from(n)
            .map(|n| Self::from_low(n))
            .map_err(|_| NumError::InvalidU256Conversion.into())
        }
      }
    )*
  };
}

macro_rules! impl_try_from_u256_unsigned {
  ($($ty:ty),* $(,)?) => {
    $(
      impl TryFrom<U256> for $ty {
        type Error = crate::Error;

        #[inline]
        fn try_from(from: U256) -> Result<Self, Self::Error> {
          let value = u128::try_from(from)?;
          <$ty>::try_from(value).map_err(|_| NumError::InvalidU256Conversion.into())
        }
      }
    )*
  };
}

macro_rules! impl_try_from_u256_signed {
  ($($ty:ty),* $(,)?) => {
    $(
      impl TryFrom<U256> for $ty {
        type Error = crate::Error;

        #[inline]
        fn try_from(from: U256) -> Result<Self, Self::Error> {
          let value = i128::try_from(from)?;
          <$ty>::try_from(value).map_err(|_| NumError::InvalidU256Conversion.into())
        }
      }
    )*
  };
}

impl_from_unsigned!(u8, u16, u32, u64, u128);
impl_try_from_signed!(i8, i16, i32, i64, i128, isize);
impl_try_from_u256_signed!(i8, i16, i32, i64, isize);
impl_try_from_u256_unsigned!(u8, u16, u32, u64, usize);

#[cfg(test)]
mod tests {
  use crate::num::{TryingNum, U256};

  #[test]
  fn basic_arithmetic_works() {
    let lhs = U256::from(5u128);
    let rhs = U256::from(3u128);
    assert_eq!(lhs.try_add(rhs).unwrap(), U256::from(8u128));
    assert_eq!(lhs.try_sub(rhs).unwrap(), U256::from(2u128));
    assert_eq!(lhs.try_mul(rhs).unwrap(), U256::from(15u128));
    assert_eq!(lhs.try_div(rhs).unwrap(), U256::from(1u128));
    assert_eq!(lhs.try_rem(rhs).unwrap(), U256::from(2u128));
  }
}
