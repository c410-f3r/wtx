use crate::{
  codec::{Decode, Encode},
  database::{
    DatabaseError,
    client::postgres::{Postgres, PostgresDecodeWrapper, PostgresEncodeWrapper, PostgresError},
  },
  misc::Usize,
};
use core::{iter::Map, slice::Iter};

const CAP: usize = 64;
const SIGN_NAN: u16 = 0b1100_0000_0000_0000;
const SIGN_NEG: u16 = 0b0100_0000_0000_0000;
const SIGN_NINF: u16 = 0b1111_0000_0000_0000;
const SIGN_PINF: u16 = 0b1101_0000_0000_0000;
const SIGN_POS: u16 = 0b0;

/// Every digit translation must follow: `d_i / 10000^(i - weight)`
///
/// ```txt
/// 123456.789 = 12 * 10000^1 + 3456 * 10000^0 + 7890 * 10000^-1
///
/// digits = [12, 3456, 7890]
/// dscale = 3
/// sign   = 0x0000 (positive)
/// weight = 1
/// ```
///
/// ```txt
/// 1.2 = 1 * 10000^0 + 2000 * 10000^-1
///
/// digits = [1, 2000]
/// dscale = 1
/// sign   = 0x0000 (positive)
/// weight = 0
/// ```
#[derive(Debug, PartialEq)]
pub(crate) enum PgNumeric<D> {
  NaN,
  Number {
    /// Base-10000 mantissa
    digits: D,
    /// Display scale
    dscale: u16,
    /// See [`Sign`]
    sign: Sign,
    /// Exponent of the first base-10000 digit
    weight: i16,
  },
  NegativeInfinite,
  PositiveInfinite,
}

impl<'de, E> Decode<'de, Postgres<E>> for PgNumeric<Map<Iter<'de, [u8; 2]>, fn(&[u8; 2]) -> u16>>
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
      digits: { numbers.iter().map(|[el0, el1]| u16::from_be_bytes([*el0, *el1])) },
      dscale,
      sign: Sign::try_from(sign)?,
      weight,
    })
  }
}

impl<D, E> Encode<Postgres<E>> for PgNumeric<D>
where
  E: From<crate::Error>,
  D: Clone + ExactSizeIterator<Item = u16>,
{
  #[inline]
  fn encode(&self, ew: &mut PostgresEncodeWrapper<'_>) -> Result<(), E> {
    let sign = match self {
      PgNumeric::NaN => SIGN_NAN,
      PgNumeric::NegativeInfinite => SIGN_NINF,
      PgNumeric::Number { digits, dscale, sign, weight } => {
        let digits_iter = digits.clone();
        let len: u16 = digits_iter.len().try_into().map_err(crate::Error::from)?;
        let _ = ew.buffer().extend_from_copyable_slices([
          len.to_be_bytes().as_slice(),
          weight.to_be_bytes().as_slice(),
          u16::from(*sign).to_be_bytes().as_slice(),
          dscale.to_be_bytes().as_slice(),
        ])?;
        for digit in digits_iter {
          ew.buffer().extend_from_copyable_slice(&digit.to_be_bytes())?;
        }
        return Ok(());
      }
      PgNumeric::PositiveInfinite => SIGN_PINF,
    };
    let _ = ew.buffer().extend_from_copyable_slices([
      0u16.to_be_bytes().as_slice(),
      0i16.to_be_bytes().as_slice(),
      sign.to_be_bytes().as_slice(),
      0u16.to_be_bytes().as_slice(),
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
    collections::VectorUsize,
    database::client::postgres::{
      Postgres, PostgresDecodeWrapper, PostgresEncodeWrapper, Ty,
      tys::pg_numeric::{PgNumeric, Sign},
    },
  };

  #[test]
  fn encodes_and_decodes() {
    let original = PgNumeric::Number {
      digits: [1234u16].into_iter(),
      dscale: 0,
      sign: Sign::Positive,
      weight: 0,
    };
    let mut buffer = VectorUsize::new();
    let mut suffix_pusher = buffer.suffix_pusher();
    let mut ew = PostgresEncodeWrapper::new(suffix_pusher.inner_mut());
    Encode::<Postgres<crate::Error>>::encode(&original, &mut ew).unwrap();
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
