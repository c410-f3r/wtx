// exp = 4(weight - i) + N
// d_i * 10^exp

use crate::{
  codec::{Decode, Encode},
  database::{
    Typed,
    client::postgres::{
      Postgres, PostgresDecodeWrapper, PostgresEncodeWrapper, PostgresError, Ty,
      tys::pg_numeric::{PgNumeric, Sign},
    },
  },
  fixed_decimal::{
    FixedDecimal, FixedDecimalError, FixedDecimalMantissa, FixedDecimalNum, FixedDecimalStorage,
    FixedDecimalStr, pow10,
  },
  misc::Usize,
  num::{Num as _, TryingNum as _, UnsignedInteger},
};
use core::hint::cold_path;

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

impl<T, const N: usize> TryFrom<FixedDecimal<T, N>> for PgNumeric<EncodeIter<T>>
where
  T: FixedDecimalStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: FixedDecimal<T, N>) -> Result<Self, Self::Error> {
    const {
      assert!(!T::NUM_LEN.is_b8());
    }
    let sign = if value.is_sign_negative() { Sign::Negative } else { Sign::Positive };
    let (digits, dscale, weight) = EncodeIter::<T>::new(value)?;
    Ok(PgNumeric::Number { digits, dscale, sign, weight })
  }
}

impl<D, T, const N: usize> TryFrom<PgNumeric<D>> for FixedDecimal<T, N>
where
  D: IntoIterator<Item = u16>,
  D::IntoIter: ExactSizeIterator,
  T: FixedDecimalStorage,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: PgNumeric<D>) -> Result<Self, Self::Error> {
    const {
      assert!(!T::NUM_LEN.is_b8());
    }

    #[inline]
    fn manage_negatives<T>(digit: u16, divisor: &mut u16, num: &mut T) -> Option<()>
    where
      T: UnsignedInteger,
    {
      match digit {
        0 => {}
        1..=9_999 => {
          if digit.try_rem(*divisor).ok()? != 0 {
            cold_path();
            return None;
          }
          let part = T::try_from(digit.checked_div(*divisor)?).ok()?;
          *num = num.try_add(part).ok()?;
        }
        _ => {
          cold_path();
          return None;
        }
      }
      *divisor = 10_000;
      Some(())
    }

    #[inline]
    fn manage_zero_or_positives<T>(digit: u16, multiplier: &mut T, num: &mut T) -> Option<()>
    where
      T: UnsignedInteger,
    {
      match digit {
        0 => {}
        1..=9_999 => {
          let part = T::try_from(digit).ok()?.try_mul(*multiplier).ok()?;
          *num = num.try_add(part).ok()?;
        }
        _ => {
          cold_path();
          return None;
        }
      }
      *multiplier = multiplier.try_div(const { T::TEN_THOUSAND.unwrap() }).ok()?;
      Some(())
    }

    let (digits, sign, weight) = match value {
      PgNumeric::NaN | PgNumeric::NegativeInfinite | PgNumeric::PositiveInfinite => {
        return Err(PostgresError::DecimalCanNotBeConvertedFromNaN.into());
      }
      PgNumeric::Number { digits, dscale: _, sign, weight } => (digits, sign, weight),
    };
    let mut digits_iter = digits.into_iter();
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
    let mut exp = i32::from(weight)
      .checked_mul(4)
      .and_then(|elem| elem.checked_add(i32::try_from(N).ok()?))
      .ok_or(PostgresError::OutOfBoundsNumericArithmetic)?;
    let mut num = T::Unsigned::ZERO;
    if exp >= 0 {
      let take = (exp.cast_unsigned() / 4).wrapping_add(1);
      let mut multiplier = pow10(exp.cast_unsigned())?;
      for digit in digits_iter.by_ref().take(*Usize::from(take)) {
        manage_zero_or_positives(digit, &mut multiplier, &mut num)
          .ok_or(PostgresError::OutOfBoundsNumericArithmetic)?;
      }
      exp = (exp % 4).wrapping_sub(4);
    }
    let mut divisor = match exp {
      -1 => 10,
      -2 => 100,
      -3 => 1_000,
      _ => 10_000,
    };
    for digit in digits_iter {
      manage_negatives(digit, &mut divisor, &mut num)
        .ok_or(PostgresError::OutOfBoundsNumericArithmetic)?;
    }
    if is_negative && num == T::MIN.unsigned_abs() {
      return Ok(FixedDecimal::from_mantissa(T::MIN));
    }
    let num_t: T = num.try_into().map_err(|_err| FixedDecimalError::Overflow)?;
    Ok(FixedDecimal::from_mantissa(if is_negative { num_t.wrapping_neg() } else { num_t }))
  }
}

#[derive(Clone, Debug, Default)]
struct EncodeIter<T>
where
  T: FixedDecimalStorage,
{
  divisor: T::Unsigned,
  last_multiplier: u16,
  mantissa: T::Unsigned,
  remaining: usize,
}

impl<T> EncodeIter<T>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn new<const N: usize>(value: FixedDecimal<T, N>) -> crate::Result<(Self, u16, i16)> {
    if value.is_zero() {
      return Ok((Self::default(), 0, 0));
    }
    let dscale = u16::try_from(N)?;
    let mantissa = value.mantissa().unsigned_abs();
    let trailing_zeros = u8::try_from((4u16.wrapping_sub(dscale % 4)) % 4)?;
    let last_multiplier = 10u16.wrapping_pow(u32::from(trailing_zeros));
    let log10: u32 = mantissa.try_log10()?.try_into().map_err(Into::into)?;
    let exp = log10.wrapping_add(u32::from(trailing_zeros)) / 4;
    let after_decimal = i32::from(dscale).wrapping_add(3) / 4;
    let weight = i16::try_from(i32::try_from(exp)?.wrapping_sub(after_decimal))?;
    let remaining = usize::try_from(exp)?.wrapping_add(1);
    let divisor = if remaining > 1 {
      pow10::<T::Unsigned>(4u32.wrapping_mul(exp).wrapping_sub(u32::from(trailing_zeros)))?
    } else {
      T::Unsigned::ONE
    };
    Ok((Self { divisor, last_multiplier, mantissa, remaining }, dscale, weight))
  }
}

impl<T> ExactSizeIterator for EncodeIter<T>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn len(&self) -> usize {
    self.remaining
  }
}

impl<T> Iterator for EncodeIter<T>
where
  T: FixedDecimalStorage,
{
  type Item = u16;

  #[inline]
  fn next(&mut self) -> Option<Self::Item> {
    let ten_thousand = const { T::Unsigned::TEN_THOUSAND.unwrap() };
    match self.remaining.checked_sub(1) {
      None => None,
      Some(0) => {
        self.remaining = 0;
        let mantissa: u16 = self.mantissa.try_into().ok()?;
        Some(mantissa.wrapping_mul(self.last_multiplier))
      }
      Some(remaining) => {
        self.remaining = remaining;
        let digit: u16 = self.mantissa.try_div(self.divisor).ok()?.try_into().ok()?;
        self.mantissa = self.mantissa.try_rem(self.divisor).ok()?;
        self.divisor = self.divisor.try_div(ten_thousand).unwrap_or_default();
        Some(digit)
      }
    }
  }

  #[inline]
  fn size_hint(&self) -> (usize, Option<usize>) {
    (self.remaining, Some(self.remaining))
  }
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
    database::client::postgres::tys::pg_numeric::PgNumeric,
    fixed_decimal::{Id16_1, Id32_2, Id64_9},
  };

  #[test]
  fn encodes_and_decodes() {
    {
      let original: Id64_9 = "-12345.67890".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = "-10000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = Id64_9::ZERO;
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = "0.0000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = "0.0001".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = "0.00000001".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = "123.4500".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(original, decoded);
    }

    {
      let original: Id64_9 = "12345.67890".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = "10000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = "100000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id64_9 = "1000000000".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id64_9::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id16_1 = "0.1".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id16_1::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }

    {
      let original: Id32_2 = "1.2".try_into().unwrap();
      let encoded = PgNumeric::try_from(original).unwrap();
      let decoded = Id32_2::try_from(encoded).unwrap();
      assert_eq!(decoded, original);
    }
  }
}
