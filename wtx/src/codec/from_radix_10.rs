// Several experiments showed that carrying an error flag and only checking it at the end of an
// iteration actually slows down benchmarks. For some reason short-circuiting (branching) inside
// loops generate fewer and faster assembly.

#[cfg(all(feature = "_bench", test))]
mod bench;

use crate::num::Integer;
use core::hint::cold_path;

/// Errors of [`FromRadix10`] implementations.
#[derive(Clone, Copy, Debug)]
pub enum FromRadix10Error {
  /// One of the bytes is not a number.
  ByteNaN,
  /// Passed set of bytes is empty.
  EmptyBytes,
  /// The underlying bytes represent a number greater than its associated type capacity.
  Overflow,
  /// Unsigned number can not have initial negative signs
  UnexpectedSign,
  /// Passed set of bytes has a length greater than the maximum available number of digits.
  VeryLargeBytesLen,
}

/// Tries to convert a set of bytes into an integer value.
pub trait FromRadix10: Integer {
  /// Tries to convert a set of bytes into an integer value.
  fn from_radix_10(bytes: &[u8]) -> crate::Result<Self>;
}

#[inline(always)]
const fn ascii_to_number(byte: u8) -> Option<u8> {
  let digit = byte.wrapping_sub(b'0');
  if digit > 9 {
    cold_path();
    None
  } else {
    Some(digit)
  }
}

#[inline(always)]
fn parse_bytes<T>(bytes: &[u8]) -> crate::Result<T>
where
  T: Integer + TryFrom<u8>,
{
  let ten = <T as TryFrom<u8>>::try_from(10).unwrap_or(T::ZERO);
  macro_rules! fast_path {
    ($digits:expr, $method:ident, $result:ident) => {
      for byte in $digits {
        let Some(digit) = ascii_to_number(*byte) else {
          cold_path();
          return Err(FromRadix10Error::ByteNaN.into());
        };
        let digit = <T as TryFrom<u8>>::try_from(digit).unwrap_or(T::ZERO);
        $result = $result.wrapping_mul(ten).$method(digit);
      }
    };
  }
  macro_rules! slow_path {
    ($last_byte:ident, $method:ident, $result:ident) => {
      let Some(last_digit) = ascii_to_number(*$last_byte) else {
        cold_path();
        return Err(FromRadix10Error::ByteNaN.into());
      };
      let last_digit = <T as TryFrom<u8>>::try_from(last_digit).unwrap_or(T::ZERO);
      let (mul_result, has_mul_err) = $result.overflowing_mul(ten);
      let (final_result, has_final_err) = mul_result.$method(last_digit);
      if has_mul_err || has_final_err {
        cold_path();
        return Err(FromRadix10Error::Overflow.into());
      }
      $result = final_result;
    };
  }

  let (is_positive, digits) = match bytes.split_first() {
    Some((b'+', digits)) => (true, digits),
    Some((b'-', digits)) => {
      if !T::IS_SIGNED {
        cold_path();
        return Err(FromRadix10Error::UnexpectedSign.into());
      }
      (false, digits)
    }
    Some(_) => (true, bytes),
    None => {
      cold_path();
      return Err(FromRadix10Error::EmptyBytes.into());
    }
  };
  let len = digits.len();
  let ([prefix @ .., last_byte], true) = (digits, len <= T::MAX_DIGITS) else {
    cold_path();
    return Err(if len == 0 {
      FromRadix10Error::EmptyBytes.into()
    } else {
      FromRadix10Error::VeryLargeBytesLen.into()
    });
  };
  let mut result = T::ZERO;
  if is_positive {
    if len < T::MAX_DIGITS {
      fast_path!(digits, wrapping_add, result);
    } else {
      fast_path!(prefix, wrapping_add, result);
      slow_path!(last_byte, overflowing_add, result);
    }
  } else {
    if len < T::MAX_DIGITS {
      fast_path!(digits, wrapping_sub, result);
    } else {
      fast_path!(prefix, wrapping_sub, result);
      slow_path!(last_byte, overflowing_sub, result);
    }
  }
  Ok(result)
}

macro_rules! implement {
  ($($ty:ty),+) => {
    $(
      impl FromRadix10 for $ty {
        #[inline(always)]
        fn from_radix_10(bytes: &[u8]) -> crate::Result<Self> {
          parse_bytes(bytes)
        }
      }
    )+
  };
}

implement!(i8, i16, i32, i64, i128, isize);
implement!(u8, u16, u32, u64, u128, usize);

#[cfg(test)]
mod test {
  use crate::codec::FromRadix10;

  #[test]
  fn has_correct_outputs() {
    assert_eq!(u8::from_radix_10(b"0").unwrap(), 0);
    assert_eq!(u8::from_radix_10(b"000").unwrap(), 0);
    assert_eq!(u8::from_radix_10(b"25").unwrap(), 25);
    assert_eq!(u8::from_radix_10(b"255").unwrap(), 255);
    assert!(u8::from_radix_10(b"").is_err());
    assert!(u8::from_radix_10(b"-").is_err());
    assert!(u8::from_radix_10(b"-0").is_err());
    assert!(u8::from_radix_10(b"25foo").is_err());
    assert!(u8::from_radix_10(b"1000").is_err());

    assert_eq!(i8::from_radix_10(b"0").unwrap(), 0);
    assert_eq!(i8::from_radix_10(b"000").unwrap(), 0);
    assert_eq!(i8::from_radix_10(b"-0").unwrap(), 0);
    assert_eq!(i8::from_radix_10(b"25").unwrap(), 25);
    assert_eq!(i8::from_radix_10(b"-25").unwrap(), -25);
    assert_eq!(i8::from_radix_10(b"127").unwrap(), 127);
    assert_eq!(i8::from_radix_10(b"-127").unwrap(), -127);
    assert_eq!(i8::from_radix_10(b"-128").unwrap(), -128);
    assert!(i8::from_radix_10(b"").is_err());
    assert!(i8::from_radix_10(b"-").is_err());
    assert!(i8::from_radix_10(b"25foo").is_err());
    assert!(i8::from_radix_10(b"-25foo").is_err());
    assert!(i8::from_radix_10(b"128").is_err());
    assert!(i8::from_radix_10(b"-129").is_err());
    assert!(i8::from_radix_10(b"1000").is_err());
    assert!(i8::from_radix_10(b"-1000").is_err());
  }
}
