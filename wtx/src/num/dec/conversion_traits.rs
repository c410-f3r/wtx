use crate::num::{
  I256, Integer as _, U256,
  dec::{Dec, DecError, DecStorage},
};

impl<T, const N: usize> TryFrom<Dec<T, N>> for f32
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "out of bounds are purposefully converted to inf"
  )]
  #[inline]
  fn try_from(value: Dec<T, N>) -> crate::Result<Self> {
    Ok(f64::try_from(value)? as f32)
  }
}

impl<T, const N: usize> TryFrom<Dec<T, N>> for f64
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "integers are lossy converted"
  )]
  #[inline]
  fn try_from(value: Dec<T, N>) -> crate::Result<Self> {
    let unsigned_abs: u128 = value.0.unsigned_abs().try_into().map_err(Into::into)?;
    let scaled = unsigned_abs as f64 / Dec::<T, N>::INTEGER_MULTIPLIER_U64 as f64;
    Ok(if value.0.is_sign_negative() { -scaled } else { scaled })
  }
}

impl<T, const N: usize> TryFrom<I256> for Dec<T, N>
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: I256) -> crate::Result<Self> {
    const { Self::CHECK }
    let integer = T::try_from(value).map_err(Into::into)?;
    let mantissa = integer.try_mul(Self::integer_multiplier())?;
    Ok(Self::from_mantissa(mantissa))
  }
}

impl<T, const N: usize> TryFrom<U256> for Dec<T, N>
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: U256) -> crate::Result<Self> {
    const { Self::CHECK }
    let integer = T::try_from(value).map_err(Into::into)?;
    let mantissa = integer.try_mul(Self::integer_multiplier())?;
    Ok(Self::from_mantissa(mantissa))
  }
}

impl<T, const N: usize> TryFrom<Dec<T, N>> for I256
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: Dec<T, N>) -> crate::Result<Self> {
    let (integer, fraction) = value.parts();
    if fraction != T::ZERO {
      return Err(DecError::HasFractions.into());
    }
    let unsigned: u128 = integer.unsigned_abs().try_into().map_err(Into::into)?;
    I256::from_parts(integer.is_sign_negative(), U256::from(unsigned))
  }
}

impl<T, const N: usize> TryFrom<Dec<T, N>> for U256
where
  T: DecStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: Dec<T, N>) -> crate::Result<Self> {
    let (integer, fraction) = value.parts();
    if fraction != T::ZERO {
      return Err(DecError::HasFractions.into());
    }
    let unsigned: u128 = integer.try_into().map_err(Into::into)?;
    Ok(U256::from(unsigned))
  }
}

macro_rules! impl_integers {
  ($($ty:ty),* $(,)?) => {
    $(
      impl<T, const N: usize> TryFrom<$ty> for Dec<T, N>
      where
        T: DecStorage,
      {
        type Error = crate::Error;

        #[inline]
        fn try_from(value: $ty) -> crate::Result<Self> {
          const { Self::CHECK }
          let integer = T::try_from(value).map_err(Into::into)?;
          let mantissa = integer.try_mul(Self::integer_multiplier())?;
          Ok(Self::from_mantissa(mantissa))
        }
      }

      impl<T, const N: usize> TryFrom<Dec<T, N>> for $ty
      where
        T: DecStorage,
      {
        type Error = crate::Error;

        #[inline]
        fn try_from(value: Dec<T, N>) -> crate::Result<Self> {
          let (integer, fraction) = value.parts();
          if fraction != T::ZERO {
            return Err(DecError::HasFractions.into());
          }
          integer.try_into().map_err(Into::into)
        }
      }
    )*
  };
}

impl_integers!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
