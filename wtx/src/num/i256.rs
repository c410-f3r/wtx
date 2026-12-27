use crate::{
  codec::nstr::nstr256,
  num::{
    Integer, Num, NumError, NumLen, OverflowingNum, SaturatingNum, SignedInteger, TryingNum, U256,
    Usize, WrappingNum,
    wide256::{self, Limbs},
  },
};
use core::{
  cmp::Ordering,
  fmt::{Debug, Display, Formatter},
  ops::BitAnd,
};

/// Signed big-endian 256 bit integer type.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Default)]
pub struct I256 {
  /// High
  high: u128,
  /// Low
  low: u128,
}

impl I256 {
  const SIGN_BIT_HIGH: u128 = 1u128 << 127;

  /// The minimum representable `I256` value.
  pub const MIN: I256 = I256::new(Self::SIGN_BIT_HIGH, 0);
  /// The value `0` represented as an `I256`.
  pub const ZERO: I256 = I256::new(0, 0);
  /// The value `1` represented as an `I256`.
  pub const ONE: I256 = I256::new(0, 1);
  /// The maximum representable `I256` value.
  pub const MAX: I256 = I256::new(Self::SIGN_BIT_HIGH - 1, u128::MAX);

  /// New instance with the provided raw two's complement data.
  #[inline]
  pub const fn new(high: u128, low: u128) -> Self {
    Self { high, low }
  }

  /// New instance from an `i128`, sign-extending it to 256 bits.
  #[inline]
  pub const fn from_low(low: i128) -> Self {
    let bits = u128::from_le_bytes(low.to_le_bytes());
    if low < 0 { Self::new(u128::MAX, bits) } else { Self::new(0, bits) }
  }

  #[inline(always)]
  const fn from_limbs(limbs: Limbs) -> Self {
    Self::new(limbs.0, limbs.1)
  }

  #[inline(always)]
  const fn limbs(self) -> Limbs {
    (self.high, self.low)
  }

  #[inline(always)]
  fn magnitude_limbs(self) -> Limbs {
    if self.is_sign_negative() { wide256::wrapping_neg(self.limbs()) } else { self.limbs() }
  }
}

impl Integer for I256 {
  const MIN_I128: i128 = i128::MIN;
  const MAX_U128: u128 = u128::MAX;

  type Unsigned = U256;

  #[inline]
  fn from_parts(is_negative: bool, value: Self::Unsigned) -> crate::Result<Self> {
    let limbs = (value.high(), value.low());
    let limit = if is_negative { Self::MIN.limbs() } else { Self::MAX.limbs() };
    if limbs > limit {
      return Err(NumError::InvalidIntegerParts.into());
    }
    let bits = if is_negative { wide256::wrapping_neg(limbs) } else { limbs };
    Ok(Self::from_limbs(bits))
  }

  #[inline]
  fn cast_unsigned(self) -> Self::Unsigned {
    U256::new(self.high, self.low)
  }

  #[inline]
  fn try_neg(self) -> crate::Result<Self> {
    if self == Self::MIN {
      return Err(NumError::NegOverflow.into());
    }
    Ok(Self::from_limbs(wide256::wrapping_neg(self.limbs())))
  }

  #[inline]
  fn unsigned_abs(self) -> Self::Unsigned {
    let limbs = self.magnitude_limbs();
    U256::new(limbs.0, limbs.1)
  }
}

impl SignedInteger for I256 {}

impl Num for I256 {
  const MIN: Self = I256::MIN;
  const ZERO: Self = I256::ZERO;
  const ONE: Self = I256::ONE;
  const TWO: Self = Self::from_low(2);
  const THREE: Self = Self::from_low(3);
  const FOUR: Self = Self::from_low(4);
  const FIVE: Self = Self::from_low(5);
  const SIX: Self = Self::from_low(6);
  const SEVEN: Self = Self::from_low(7);
  const EIGHT: Self = Self::from_low(8);
  const NINE: Self = Self::from_low(9);
  const TEN: Self = Self::from_low(10);
  const ONE_HUNDRED: Self = Self::from_low(100);
  const ONE_THOUSAND: Option<Self> = Some(Self::from_low(1_000));
  const TEN_THOUSAND: Option<Self> = Some(Self::from_low(10_000));
  const ONE_HUNDRED_THOUSAND: Option<Self> = Some(Self::from_low(100_000));
  const ONE_MILLION: Option<Self> = Some(Self::from_low(1_000_000));
  const TEN_MILLION: Option<Self> = Some(Self::from_low(10_000_000));
  const ONE_HUNDRED_MILLION: Option<Self> = Some(Self::from_low(100_000_000));
  const ONE_BILLION: Option<Self> = Some(Self::from_low(1_000_000_000));
  const MAX: Self = I256::MAX;

  const BITS_LEN: u16 = 256;
  const BYTES_LEN: u8 = 32;
  const IS_SIGNED: bool = true;
  const NUM_LEN: NumLen = NumLen::B256;
  const STR_CAP: usize = 78;

  type Array = [u8; 32];

  #[inline]
  fn from_le_bytes(array: Self::Array) -> Self {
    Self::from_limbs(wide256::from_le_bytes(array))
  }

  #[inline]
  fn is_sign_negative(self) -> bool {
    self.high >= Self::SIGN_BIT_HIGH
  }

  #[inline]
  fn is_sign_positive(self) -> bool {
    !self.is_sign_negative()
  }

  #[inline]
  fn to_le_bytes(self) -> Self::Array {
    wide256::to_le_bytes(self.limbs())
  }
}

impl OverflowingNum for I256 {
  #[inline]
  fn overflowing_add(self, rhs: Self) -> (Self, bool) {
    let (limbs, _) = wide256::overflowing_add(self.limbs(), rhs.limbs());
    let instance = Self::from_limbs(limbs);
    let overflow = self.is_sign_negative() == rhs.is_sign_negative()
      && instance.is_sign_negative() != self.is_sign_negative();
    (instance, overflow)
  }

  #[inline]
  fn overflowing_mul(self, rhs: Self) -> (Self, bool) {
    let (magnitude, unsigned_overflow) =
      wide256::overflowing_mul(self.magnitude_limbs(), rhs.magnitude_limbs());
    let negative = self.is_sign_negative() ^ rhs.is_sign_negative();
    if let Ok(rslt) = Self::from_parts(negative, U256::new(magnitude.0, magnitude.1)) {
      (rslt, unsigned_overflow)
    } else {
      let bits = if negative { wide256::wrapping_neg(magnitude) } else { magnitude };
      (Self::from_limbs(bits), true)
    }
  }

  #[inline]
  fn overflowing_sub(self, rhs: Self) -> (Self, bool) {
    let (limbs, _) = wide256::overflowing_sub(self.limbs(), rhs.limbs());
    let instance = Self::from_limbs(limbs);
    let overflow = self.is_sign_negative() != rhs.is_sign_negative()
      && instance.is_sign_negative() != self.is_sign_negative();
    (instance, overflow)
  }
}

impl SaturatingNum for I256 {
  #[inline]
  fn saturating_add(self, rhs: Self) -> Self {
    let (rslt, overflow) = self.overflowing_add(rhs);
    if overflow { if self.is_sign_negative() { Self::MIN } else { Self::MAX } } else { rslt }
  }

  #[inline]
  fn saturating_mul(self, rhs: Self) -> Self {
    let (rslt, overflow) = self.overflowing_mul(rhs);
    if overflow {
      if self.is_sign_negative() ^ rhs.is_sign_negative() { Self::MIN } else { Self::MAX }
    } else {
      rslt
    }
  }

  #[inline]
  fn saturating_sub(self, rhs: Self) -> Self {
    let (rslt, overflow) = self.overflowing_sub(rhs);
    if overflow { if self.is_sign_negative() { Self::MIN } else { Self::MAX } } else { rslt }
  }
}

impl TryingNum for I256 {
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
    if rhs == Self::ZERO {
      return Err(NumError::DivOverflow.into());
    }
    let (magnitude, _) = wide256::div_rem(self.magnitude_limbs(), rhs.magnitude_limbs())
      .ok_or(NumError::DivOverflow)?;
    let is_negative = self.is_sign_negative() ^ rhs.is_sign_negative();
    Self::from_parts(is_negative, U256::new(magnitude.0, magnitude.1))
      .map_err(|_err| NumError::DivOverflow.into())
  }

  #[inline]
  fn try_log10(&self) -> crate::Result<Self> {
    if self.is_sign_negative() || *self == Self::ZERO {
      return Err(NumError::Log10Overflow.into());
    }
    let log = wide256::log10(self.limbs()).ok_or(NumError::Log10Overflow)?;
    Ok(Self::from_low(i128::from(log)))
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
    if rhs == Self::ZERO || (*self == Self::MIN && rhs == Self::from_low(-1)) {
      return Err(NumError::RemOverflow.into());
    }
    let (_, magnitude) = wide256::div_rem(self.magnitude_limbs(), rhs.magnitude_limbs())
      .ok_or(NumError::RemOverflow)?;
    let negative = self.is_sign_negative();
    Self::from_parts(negative, U256::new(magnitude.0, magnitude.1))
      .map_err(|_err| NumError::RemOverflow.into())
  }

  #[inline]
  fn try_sqrt(&self) -> crate::Result<Self> {
    if self.is_sign_negative() {
      return Err(NumError::SqrtOverflow.into());
    }
    let root = U256::new(self.high, self.low).try_sqrt()?;
    Self::from_parts(false, root).map_err(|_err| NumError::SqrtOverflow.into())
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

impl WrappingNum for I256 {
  #[inline]
  fn wrapping_abs(self) -> Self {
    if self.is_sign_negative() { self.wrapping_neg() } else { self }
  }

  #[inline]
  fn wrapping_add(self, rhs: Self) -> Self {
    Self::from_limbs(wide256::overflowing_add(self.limbs(), rhs.limbs()).0)
  }

  #[inline]
  fn wrapping_mul(self, rhs: Self) -> Self {
    Self::from_limbs(wide256::overflowing_mul(self.limbs(), rhs.limbs()).0)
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
    let shift = rhs & 0b1111_1111;
    if shift == 0 {
      return self;
    }
    let (mut high, mut low) = wide256::wrapping_shr(self.limbs(), shift);
    if !self.is_sign_negative() {
      return Self::new(high, low);
    }
    match shift.cmp(&128) {
      Ordering::Less => {
        high |= u128::MAX << 128.wrapping_sub(shift);
      }
      Ordering::Equal => {
        high = u128::MAX;
      }
      Ordering::Greater => {
        high = u128::MAX;
        low |= u128::MAX << 256.wrapping_sub(shift);
      }
    }
    Self::new(high, low)
  }

  #[inline]
  fn wrapping_sub(self, rhs: Self) -> Self {
    Self::from_limbs(wide256::overflowing_sub(self.limbs(), rhs.limbs()).0)
  }
}

impl BitAnd for I256 {
  type Output = Self;

  #[inline]
  fn bitand(self, rhs: Self) -> Self::Output {
    Self::new(self.high & rhs.high, self.low & rhs.low)
  }
}

impl PartialOrd for I256 {
  #[inline]
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl Ord for I256 {
  #[inline]
  fn cmp(&self, other: &Self) -> Ordering {
    match (self.is_sign_negative(), other.is_sign_negative()) {
      (true, false) => Ordering::Less,
      (false, true) => Ordering::Greater,
      _ => self.limbs().cmp(&other.limbs()),
    }
  }
}

impl Debug for I256 {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&nstr256(*self))
  }
}

impl Display for I256 {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&nstr256(*self))
  }
}

impl From<isize> for I256 {
  #[inline]
  fn from(n: isize) -> Self {
    Self::from_low(n.try_into().unwrap_or_default())
  }
}

impl From<usize> for I256 {
  #[inline]
  fn from(n: usize) -> Self {
    Self::from_low(Usize::from_usize(n).into_u64().into())
  }
}

impl TryFrom<U256> for I256 {
  type Error = crate::Error;

  #[inline]
  fn try_from(from: U256) -> Result<Self, Self::Error> {
    let high = from.high();
    let low = from.low();
    if (high, low) > Self::MAX.limbs() {
      return Err(NumError::InvalidI256Conversion.into());
    }
    Ok(Self::new(high, low))
  }
}

impl TryFrom<I256> for U256 {
  type Error = crate::Error;

  #[inline]
  fn try_from(from: I256) -> Result<Self, Self::Error> {
    if from.is_sign_negative() {
      return Err(NumError::InvalidI256Conversion.into());
    }
    Ok(U256::new(from.high, from.low))
  }
}

impl TryFrom<I256> for i128 {
  type Error = crate::Error;

  #[inline]
  fn try_from(from: I256) -> Result<Self, Self::Error> {
    let (high, low) = from.magnitude_limbs();
    if high != 0 {
      return Err(NumError::InvalidI256Conversion.into());
    }
    <i128 as Integer>::from_parts(from.is_sign_negative(), low)
      .map_err(|_err| NumError::InvalidI256Conversion.into())
  }
}

impl TryFrom<I256> for u128 {
  type Error = crate::Error;

  #[inline]
  fn try_from(from: I256) -> Result<Self, Self::Error> {
    if from.is_sign_negative() || from.high != 0 {
      return Err(NumError::InvalidI256Conversion.into());
    }
    Ok(from.low)
  }
}

macro_rules! impl_from_unsigned {
  ($($ty:ty),* $(,)?) => {
    $(
      impl From<$ty> for I256 {
        #[inline]
        fn from(n: $ty) -> Self {
          Self::new(0, u128::from(n))
        }
      }
    )*
  };
}

macro_rules! impl_from_signed {
  ($($ty:ty),* $(,)?) => {
    $(
      impl From<$ty> for I256 {
        #[inline]
        fn from(n: $ty) -> Self {
          Self::from_low(i128::from(n))
        }
      }
    )*
  };
}

macro_rules! impl_try_from_i256_signed {
  ($($ty:ty),* $(,)?) => {
    $(
      impl TryFrom<I256> for $ty {
        type Error = crate::Error;

        #[inline]
        fn try_from(from: I256) -> Result<Self, Self::Error> {
          let value = i128::try_from(from)?;
          <$ty>::try_from(value).map_err(|_err| NumError::InvalidI256Conversion.into())
        }
      }
    )*
  };
}

macro_rules! impl_try_from_i256_unsigned {
  ($($ty:ty),* $(,)?) => {
    $(
      impl TryFrom<I256> for $ty {
        type Error = crate::Error;

        #[inline]
        fn try_from(from: I256) -> Result<Self, Self::Error> {
          let value = u128::try_from(from)?;
          <$ty>::try_from(value).map_err(|_err| NumError::InvalidI256Conversion.into())
        }
      }
    )*
  };
}

impl_from_unsigned!(u8, u16, u32, u64, u128);
impl_from_signed!(i8, i16, i32, i64, i128);
impl_try_from_i256_signed!(i8, i16, i32, i64, isize);
impl_try_from_i256_unsigned!(u8, u16, u32, u64, usize);

#[cfg(test)]
mod tests {
  use crate::num::{I256, TryingNum};

  #[test]
  fn arithmetic_works() {
    let lhs = I256::from(-5i128);
    let rhs = I256::from(3i128);
    assert_eq!(lhs.try_add(rhs).unwrap(), I256::from(-2i128));
    assert_eq!(lhs.try_sub(rhs).unwrap(), I256::from(-8i128));
    assert_eq!(lhs.try_mul(rhs).unwrap(), I256::from(-15i128));
    assert_eq!(lhs.try_div(rhs).unwrap(), I256::from(-1i128));
    assert_eq!(lhs.try_rem(rhs).unwrap(), I256::from(-2i128));
  }
}
