use crate::{
  codec::{Decode, Encode},
  collections::ArrayVectorCopy,
  database::{
    DatabaseError,
    client::postgres::{Postgres, PostgresDecodeWrapper, PostgresEncodeWrapper, PostgresError},
  },
  misc::Usize,
};
use core::{iter::Map, slice::Iter};

pub(crate) type PgNumericArray = ArrayVectorCopy<i16, CAP>;

const CAP: usize = 64;
const SIGN_NAN: u16 = 0b1100_0000_0000_0000;
const SIGN_NEG: u16 = 0b0100_0000_0000_0000;
const SIGN_NINF: u16 = 0b1111_0000_0000_0000;
const SIGN_PINF: u16 = 0b1101_0000_0000_0000;
const SIGN_POS: u16 = 0b0;

#[derive(Debug, PartialEq)]
pub(crate) enum PgNumeric<D> {
  NaN,
  Number {
    /// Base-10000 mantissa. For example, `12345678` is stored as `1234 5678` (4 bytes).
    digits: D,
    /// Display scale
    dscale: u16,
    sign: Sign,
    /// What actually describes the number of decimals
    weight: i16,
  },
  NegativeInfinite,
  PositiveInfinite,
}

impl<D> PgNumeric<D>
where
  D: Default,
{
  pub(crate) fn zero_num() -> Self {
    PgNumeric::Number { digits: D::default(), dscale: 0, sign: Sign::Positive, weight: 0 }
  }
}

impl<'de, E> Decode<'de, Postgres<E>> for PgNumeric<Map<Iter<'de, [u8; 2]>, fn(&[u8; 2]) -> i16>>
where
  E: From<crate::Error>,
{
  #[inline]
  fn decode(dw: &mut PostgresDecodeWrapper<'de, '_>) -> Result<Self, E> {
    let [b0, b1, b2, b3, b4, b5, b6, b7, rest @ ..] = dw.bytes() else {
      return Err(E::from(
        DatabaseError::UnexpectedBufferSize {
          expected: 8,
          received: Usize::from(dw.bytes().len()).into_u64().try_into().unwrap_or(u32::MAX),
        }
        .into(),
      ));
    };
    let digits: u8 = u16::from_be_bytes([*b0, *b1]).try_into().map_err(crate::Error::from)?;
    let digits_usize = usize::from(digits);
    let weight = i16::from_be_bytes([*b2, *b3]);
    let sign = u16::from_be_bytes([*b4, *b5]);
    let dscale = u16::from_be_bytes([*b6, *b7]);
    match sign {
      SIGN_NAN => return Ok(PgNumeric::NaN),
      SIGN_NINF => return Ok(PgNumeric::NegativeInfinite),
      SIGN_PINF => return Ok(PgNumeric::PositiveInfinite),
      _ => {}
    }
    if digits_usize > CAP {
      return Err(E::from(PostgresError::VeryLargeDecimal.into()));
    }
    let (numbers, numbers_rest) = rest.as_chunks::<2>();
    let (true, []) = (numbers.len() == digits_usize, numbers_rest) else {
      return Err(E::from(
        DatabaseError::UnexpectedBufferSize {
          expected: digits.into(),
          received: numbers.len().try_into().unwrap_or(u32::MAX),
        }
        .into(),
      ));
    };
    Ok(PgNumeric::Number {
      digits: { numbers.iter().map(|[el0, el1]| i16::from_be_bytes([*el0, *el1])) },
      dscale,
      sign: Sign::try_from(sign)?,
      weight,
    })
  }
}

impl<D, E> Encode<Postgres<E>> for PgNumeric<D>
where
  E: From<crate::Error>,
  for<'any> &'any D: IntoIterator<Item = &'any i16, IntoIter: ExactSizeIterator>,
{
  #[inline]
  fn encode(&self, ew: &mut PostgresEncodeWrapper<'_>) -> Result<(), E> {
    let sign = match self {
      PgNumeric::NaN => SIGN_NAN,
      PgNumeric::NegativeInfinite => SIGN_NINF,
      PgNumeric::Number { digits, dscale, sign, weight } => {
        let digits_iter = digits.into_iter();
        let len: i16 = digits_iter.len().try_into().map_err(crate::Error::from)?;
        let _ = ew.buffer().extend_from_copyable_slices([
          &len.to_be_bytes()[..],
          &weight.to_be_bytes()[..],
          &u16::from(*sign).to_be_bytes()[..],
          &dscale.to_be_bytes()[..],
        ])?;
        for digit in digits_iter {
          ew.buffer().extend_from_copyable_slice(&digit.to_be_bytes())?;
        }
        return Ok(());
      }
      PgNumeric::PositiveInfinite => SIGN_PINF,
    };
    let _ = ew.buffer().extend_from_copyable_slices([
      &0i16.to_be_bytes()[..],
      &0i16.to_be_bytes()[..],
      &sign.to_be_bytes()[..],
      &0u16.to_be_bytes()[..],
    ])?;
    Ok(())
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Sign {
  Negative,
  Positive,
}

impl From<Sign> for u16 {
  #[inline]
  fn from(from: Sign) -> Self {
    match from {
      Sign::Negative => SIGN_NEG,
      Sign::Positive => SIGN_POS,
    }
  }
}

impl TryFrom<u16> for Sign {
  type Error = crate::Error;

  #[inline]
  fn try_from(from: u16) -> Result<Self, Self::Error> {
    Ok(match from {
      SIGN_NAN => return Err(PostgresError::DecimalCanNotBeConvertedFromNaN.into()),
      SIGN_NEG => Self::Negative,
      SIGN_POS => Self::Positive,
      _ => {
        return Err(crate::Error::UnexpectedUint {
          identifier: "Sign".try_into().unwrap_or_default(),
          received: from,
        });
      }
    })
  }
}

#[cfg(test)]
mod tests {
  use crate::{
    codec::{Decode, Encode},
    collections::{ArrayVectorCopy, VectorUsize},
    database::client::postgres::{
      Postgres, PostgresDecodeWrapper, PostgresEncodeWrapper, Ty,
      tys::pg_numeric::{CAP, PgNumeric, PgNumericArray, Sign},
    },
  };

  #[test]
  fn encodes_and_decodes() {
    let original = PgNumeric::Number {
      digits: {
        let mut arr = [0i16; CAP];
        arr[0] = 1234;
        ArrayVectorCopy::from_parts(arr, Some(1))
      },
      dscale: 0,
      sign: Sign::Positive,
      weight: 0,
    };
    let mut buffer = VectorUsize::new();
    let mut suffix_pusher = buffer.suffix_pusher();
    let mut ew = PostgresEncodeWrapper::new(suffix_pusher.inner_mut());
    <PgNumeric<PgNumericArray> as Encode<Postgres<crate::Error>>>::encode(&original, &mut ew)
      .unwrap();
    let mut dw = PostgresDecodeWrapper::new(suffix_pusher.curr(), "", Ty::Numeric);
    let decoded = <PgNumeric<_> as Decode<Postgres<crate::Error>>>::decode(&mut dw).unwrap();
    match decoded {
      PgNumeric::Number { mut digits, dscale, sign, weight } => {
        assert_eq!(digits.len(), 1);
        assert_eq!(digits.next(), Some(1234));
        assert_eq!(dscale, 0);
        assert_eq!(sign, Sign::Positive);
        assert_eq!(weight, 0);
      }
      _ => panic!(),
    }
  }
}
