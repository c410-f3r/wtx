use crate::{
  codec::{Decode, Encode},
  collections::ArrayVectorCopy,
  database::{
    Typed,
    client::postgres::{
      Postgres, PostgresDecodeWrapper, PostgresEncodeWrapper, PostgresError, Ty,
      tys::pg_numeric::{PgNumeric, PgNumericArray, Sign},
    },
  },
  fixed_decimal::{
    FixedDecimal, FixedDecimalError, FixedDecimalMantissa, FixedDecimalNum, FixedDecimalStorage,
    FixedDecimalStr,
  },
  num::TryingNum as _,
};

impl<E, T, const N: usize> Decode<'_, Postgres<E>> for FixedDecimal<T, N>
where
  E: From<crate::Error>,
  T: FixedDecimalStorage,
{
  #[inline]
  fn decode(dw: &mut PostgresDecodeWrapper<'_, '_>) -> Result<Self, E> {
    Ok(PgNumeric::decode(dw)?.try_into()?)
  }
}

impl<E, T, const N: usize> Encode<Postgres<E>> for FixedDecimal<T, N>
where
  E: From<crate::Error>,
  T: FixedDecimalStorage,
{
  #[inline]
  fn encode(&self, ew: &mut PostgresEncodeWrapper<'_>) -> Result<(), E> {
    PgNumeric::try_from(*self)?.encode(ew)
  }
}

impl<E, T, const N: usize> Typed<Postgres<E>> for FixedDecimal<T, N>
where
  E: From<crate::Error>,
  T: FixedDecimalStorage,
{
  #[inline]
  fn runtime_ty(&self) -> Option<Ty> {
    <Self as Typed<Postgres<E>>>::static_ty()
  }

  #[inline]
  fn static_ty() -> Option<Ty> {
    Some(Ty::Numeric)
  }
}

impl<T, const N: usize> TryFrom<FixedDecimal<T, N>> for PgNumeric<PgNumericArray>
where
  T: FixedDecimalStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: FixedDecimal<T, N>) -> Result<Self, Self::Error> {
    if value.is_zero() {
      return Ok(PgNumeric::zero_num());
    }

    let dscale = u16::try_from(N)?;

    let mantissa_u64: u64 = value.mantissa().unsigned_abs().try_into().map_err(Into::into)?;
    let mut mantissa_u128: u128 = mantissa_u64.into();
    let diff = dscale % 4;
    if diff > 0 {
      let remainder = 4u32.wrapping_sub(u32::from(diff));
      let pow = u128::from(10u32.try_pow_u32(remainder)?);
      mantissa_u128 = mantissa_u128.try_mul(pow)?;
    }

    let mut digits = ArrayVectorCopy::new();
    while mantissa_u128 != 0 {
      digits.push(i16::try_from(mantissa_u128 % 10_000)?)?;
      mantissa_u128 /= 10_000;
    }
    digits.reverse();

    let after_decimal = i16::try_from(dscale.wrapping_add(3) / 4)?;
    let weight = i16::from(digits.len()).wrapping_sub(after_decimal).wrapping_sub(1);

    while let Some(&0) = digits.last() {
      let _ = digits.pop();
    }

    Ok(PgNumeric::Number {
      digits,
      dscale,
      sign: if value.is_sign_negative() { Sign::Negative } else { Sign::Positive },
      weight,
    })
  }
}

impl<D, T, const N: usize> TryFrom<PgNumeric<D>> for FixedDecimal<T, N>
where
  D: IntoIterator<Item = i16>,
  D::IntoIter: ExactSizeIterator,
  T: FixedDecimalStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: PgNumeric<D>) -> Result<Self, Self::Error> {
    let (digits, sign, weight) = match value {
      PgNumeric::NaN | PgNumeric::NegativeInfinite | PgNumeric::PositiveInfinite => {
        return Err(PostgresError::DecimalCanNotBeConvertedFromNaN.into());
      }
      PgNumeric::Number { digits, dscale: _, sign, weight } => (digits, sign, weight),
    };
    let digits_iter = digits.into_iter();
    if digits_iter.len() == 0 {
      return Ok(FixedDecimal::ZERO);
    }
    let is_negative = match sign {
      Sign::Positive => false,
      Sign::Negative => {
        if !T::IS_SIGNED {
          return Err(FixedDecimalError::UnexpectedSign.into());
        }
        true
      }
    };
    let mut exponent = i32::from(weight)
      .checked_mul(4)
      .and_then(|elem| elem.checked_add(i32::try_from(N).ok()?))
      .ok_or(PostgresError::OutOfBoundsNumericArithmetic)?;
    let mut num_u128 = 0u128;
    for digit_i16 in digits_iter {
      let opt = manage_into_fixed_decimal_iteration(&mut exponent, &mut num_u128, digit_i16);
      opt.ok_or(PostgresError::OutOfBoundsNumericArithmetic)?;
    }
    if is_negative && num_u128 == T::MIN_I128.unsigned_abs() {
      return Ok(FixedDecimal::from_mantissa(T::MIN));
    }
    if num_u128 > T::MAX_U128 {
      return Err(FixedDecimalError::Overflow.into());
    }
    let num_t = T::try_from(u64::try_from(num_u128)?).map_err(|_er| FixedDecimalError::Overflow)?;
    Ok(FixedDecimal::from_mantissa(if is_negative { num_t.wrapping_neg() } else { num_t }))
  }
}

#[inline]
fn manage_into_fixed_decimal_iteration(
  exponent: &mut i32,
  num: &mut u128,
  digit_i16: i16,
) -> Option<()> {
  let digit_u128 = u128::try_from(digit_i16).ok()?;
  if digit_u128 >= 10_000 {
    return None;
  }
  if digit_u128 != 0 {
    let part = if *exponent >= 0 {
      let exp = u32::try_from(*exponent).ok()?;
      if exp > 38 {
        return None;
      }
      digit_u128.checked_mul(10u128.pow(exp))?
    } else {
      return None;
    };
    *num = num.checked_add(part)?;
  }
  *exponent = exponent.checked_sub(4)?;
  Some(())
}

macro_rules! impl_wrapper {
  ($($name:ident),* $(,)?) => {
    $(
      impl<E, T, const N: usize> Decode<'_, Postgres<E>> for $name<T, N>
      where
        E: From<crate::Error>,
        T: FixedDecimalStorage,
      {
        #[inline]
        fn decode(dw: &mut PostgresDecodeWrapper<'_, '_>) -> Result<Self, E> {
          Ok(FixedDecimal::decode(dw)?.into())
        }
      }

      impl<E, T, const N: usize> Encode<Postgres<E>> for $name<T, N>
      where
        E: From<crate::Error>,
        T: FixedDecimalStorage,
      {
        #[inline]
        fn encode(&self, ew: &mut PostgresEncodeWrapper<'_>) -> Result<(), E> {
          self.inner().encode(ew)
        }
      }

      impl<E, T, const N: usize> Typed<Postgres<E>> for $name<T, N>
      where
        E: From<crate::Error>,
        T: FixedDecimalStorage,
      {
        #[inline]
        fn runtime_ty(&self) -> Option<Ty> {
          <FixedDecimal<T, N> as Typed<Postgres<E>>>::runtime_ty(&self.inner())
        }

        #[inline]
        fn static_ty() -> Option<Ty> {
          <FixedDecimal<T, N> as Typed<Postgres<E>>>::static_ty()
        }
      }
    )*
  };
}

impl_wrapper!(FixedDecimalMantissa, FixedDecimalNum, FixedDecimalStr);

#[cfg(test)]
mod tests {
  use crate::{
    database::client::postgres::tys::pg_numeric::{PgNumeric, PgNumericArray, Sign},
    fixed_decimal::{Id8_0, Id64_8},
  };

  #[test]
  fn encodes_and_decodes() {
    {
      let original: Id64_8 = "-12345.67890".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = "-10000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = Id64_8::ZERO;
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = "0.0000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = "0.0001".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = "0.00000001".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = "123.4500".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(original, decoded);
    }

    {
      let original: Id64_8 = "12345.67890".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = "10000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = "100000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_8 = "10000000000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_8::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }
  }

  #[test]
  fn decodes_signed_minimum() {
    let mut digits = PgNumericArray::new();
    digits.push(128).unwrap();
    let value = PgNumeric::Number { digits, dscale: 0, sign: Sign::Negative, weight: 0 };
    let decoded = Id8_0::try_from(value).unwrap();
    assert_eq!(decoded, Id8_0::MIN);
    assert_eq!(decoded.mantissa(), i8::MIN);
  }
}
