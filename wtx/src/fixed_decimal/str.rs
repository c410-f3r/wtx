// Some optimizations were retrieved from `rust_decimal` and the standard library.

use crate::{
  fixed_decimal::{FixedDecimal, FixedDecimalError, FixedDecimalStorage},
  misc::bytes_pos1,
};
use core::hint::cold_path;

#[inline(always)]
pub(crate) fn parse_bytes<T, const N: usize>(bytes: &[u8]) -> crate::Result<FixedDecimal<T, N>>
where
  T: FixedDecimalStorage,
{
  const { FixedDecimal::<T, N>::CHECK };
  let (is_positive, digits) = match bytes.split_first() {
    Some((b'+', digits)) => (true, digits),
    Some((b'-', digits)) => {
      if !T::IS_SIGNED {
        cold_path();
        return Err(FixedDecimalError::UnexpectedSign.into());
      }
      (false, digits)
    }
    Some(_) => (true, bytes),
    None => {
      cold_path();
      return Err(FixedDecimalError::EmptyBytes.into());
    }
  };
  let (integer, fraction) = match bytes_pos1(digits, b'.') {
    Some(idx) => (
      // SAFETY: `bytes_pos1` guarantees the index
      unsafe { digits.get(..idx).unwrap_unchecked() },
      // SAFETY: `bytes_pos1` guarantees the index
      unsafe { digits.get(idx.wrapping_add(1)..).unwrap_unchecked() },
    ),
    None => (digits, &[][..]),
  };
  if fraction.len() > N {
    cold_path();
    return Err(FixedDecimalError::VeryLargeBytesLen.into());
  }
  let digits_len = integer.len().wrapping_add(fraction.len());
  if digits_len == 0 {
    cold_path();
    return Err(FixedDecimalError::EmptyBytes.into());
  }
  let padding = N.wrapping_sub(fraction.len());
  let Some(mantissa_len) = digits_len.checked_add(padding) else {
    cold_path();
    return Err(FixedDecimalError::VeryLargeBytesLen.into());
  };
  let mut result = if is_positive {
    if mantissa_len < T::MAX_DIGITS {
      parse_fixed_decimal::<T, false, false>(integer, fraction, T::TEN)?
    } else {
      parse_fixed_decimal::<T, true, false>(integer, fraction, T::TEN)?
    }
  } else if mantissa_len < T::MAX_DIGITS {
    parse_fixed_decimal::<T, false, true>(integer, fraction, T::TEN)?
  } else {
    parse_fixed_decimal::<T, true, true>(integer, fraction, T::TEN)?
  };
  let multiplier_opt = match padding {
    0 => Some(T::ONE),
    1 => Some(T::TEN),
    2 => Some(T::ONE_HUNDRED),
    3 => T::ONE_THOUSAND,
    4 => T::TEN_THOUSAND,
    5 => T::ONE_HUNDRED_THOUSAND,
    6 => T::ONE_MILLION,
    7 => T::TEN_MILLION,
    8 => T::ONE_HUNDRED_MILLION,
    9 => T::ONE_BILLION,
    _ => None,
  };
  let Some(multiplier) = multiplier_opt else {
    cold_path();
    return Err(FixedDecimalError::Overflow.into());
  };
  if padding > 0 {
    if mantissa_len < T::MAX_DIGITS {
      result = result.wrapping_mul(multiplier);
    } else {
      let (final_result, has_err) = result.overflowing_mul(multiplier);
      if has_err {
        cold_path();
        return Err(FixedDecimalError::Overflow.into());
      }
      result = final_result;
    }
  }
  Ok(FixedDecimal::from_mantissa(result))
}

#[inline(always)]
const fn ascii_to_number<T>(byte: u8) -> Option<T>
where
  T: FixedDecimalStorage,
{
  let digit = byte.wrapping_sub(b'0');
  match digit {
    0 => Some(T::ZERO),
    1 => Some(T::ONE),
    2 => Some(T::TWO),
    3 => Some(T::THREE),
    4 => Some(T::FOUR),
    5 => Some(T::FIVE),
    6 => Some(T::SIX),
    7 => Some(T::SEVEN),
    8 => Some(T::EIGHT),
    9 => Some(T::NINE),
    _ => {
      cold_path();
      None
    }
  }
}

// Magic from the standard library. This is basically trying to parse digits in batches of 64bits.
#[inline(always)]
const fn has_8digits(value: u64) -> bool {
  let lhs = value.wrapping_add(0x4646_4646_4646_4646);
  let rhs = value.wrapping_sub(0x3030_3030_3030_3030);
  (lhs | rhs) & 0x8080_8080_8080_8080 == 0
}

// Magic from the standard library. This is basically trying to parse digits in batches of 64bits.
#[inline(always)]
const fn parse_8digits(mut value: u64) -> u64 {
  const MASK: u64 = 0x0000_00FF_0000_00FF;
  const MUL1: u64 = 0x000F_4240_0000_0064;
  const MUL2: u64 = 0x0000_2710_0000_0001;
  value = value.wrapping_sub(0x3030_3030_3030_3030);
  value = value.wrapping_mul(10).wrapping_add(value >> 8);
  let v1 = (value & MASK).wrapping_mul(MUL1);
  let v2 = ((value >> 16) & MASK).wrapping_mul(MUL2);
  (v1.wrapping_add(v2) >> 32) & 0xFFFF_FFFF
}

#[inline(always)]
fn parse_fixed_decimal<T, const IS_CHECKED: bool, const IS_NEG: bool>(
  integer_bytes: &[u8],
  fraction_bytes: &[u8],
  ten: T,
) -> crate::Result<T>
where
  T: FixedDecimalStorage,
{
  let integer = parse_fixed_digits_part::<T, IS_CHECKED, IS_NEG>(integer_bytes, T::ZERO, ten)?;
  parse_fixed_digits_part::<T, IS_CHECKED, IS_NEG>(fraction_bytes, integer, ten)
}

#[inline(always)]
fn parse_fixed_digits_fallback<T, const IS_CHECKED: bool, const IS_NEG: bool>(
  bytes: &[u8],
  mut result: T,
  ten: T,
) -> crate::Result<T>
where
  T: FixedDecimalStorage,
{
  for byte in bytes {
    let Some(digit) = ascii_to_number::<T>(*byte) else {
      cold_path();
      return Err(FixedDecimalError::ByteNaN.into());
    };
    if IS_CHECKED {
      let (mul_result, has_mul_err) = result.overflowing_mul(ten);
      let (final_result, has_final_err) =
        if IS_NEG { mul_result.overflowing_sub(digit) } else { mul_result.overflowing_add(digit) };
      if has_mul_err || has_final_err {
        cold_path();
        return Err(FixedDecimalError::Overflow.into());
      }
      result = final_result;
    } else if IS_NEG {
      result = result.wrapping_mul(ten).wrapping_sub(digit);
    } else {
      result = result.wrapping_mul(ten).wrapping_add(digit);
    }
  }
  Ok(result)
}

#[inline(always)]
fn parse_fixed_digits_part<T, const IS_CHECKED: bool, const IS_NEG: bool>(
  bytes: &[u8],
  mut result: T,
  ten: T,
) -> crate::Result<T>
where
  T: FixedDecimalStorage,
{
  let mut remaining = bytes;
  let Some(multiplier) = T::ONE_HUNDRED_MILLION else {
    return parse_fixed_digits_fallback::<T, IS_CHECKED, IS_NEG>(bytes, result, ten);
  };
  while let [b0, b1, b2, b3, b4, b5, b6, b7, rest @ ..] = remaining {
    let word = u64::from_le_bytes([*b0, *b1, *b2, *b3, *b4, *b5, *b6, *b7]);
    if !has_8digits(word) {
      break;
    }
    let Ok(chunk) = T::try_from(parse_8digits(word)) else {
      return parse_fixed_digits_fallback::<T, IS_CHECKED, IS_NEG>(remaining, result, ten);
    };
    if IS_CHECKED {
      let (mul_result, has_mul_err) = result.overflowing_mul(multiplier);
      let (final_result, has_final_err) =
        if IS_NEG { mul_result.overflowing_sub(chunk) } else { mul_result.overflowing_add(chunk) };
      if has_mul_err || has_final_err {
        cold_path();
        return Err(FixedDecimalError::Overflow.into());
      }
      result = final_result;
    } else if IS_NEG {
      result = result.wrapping_mul(multiplier).wrapping_sub(chunk);
    } else {
      result = result.wrapping_mul(multiplier).wrapping_add(chunk);
    }
    remaining = rest;
  }
  parse_fixed_digits_fallback::<T, IS_CHECKED, IS_NEG>(remaining, result, ten)
}

#[cfg(test)]
mod test {
  use crate::fixed_decimal::Id64_8;

  #[test]
  fn has_correct_outputs() {
    assert_eq!(Id64_8::try_from(b"0").unwrap().mantissa(), 0);
    assert_eq!(Id64_8::try_from(b"00025").unwrap().mantissa(), 2500000000);
    assert_eq!(Id64_8::try_from(b"+25").unwrap().mantissa(), 2500000000);
    assert_eq!(Id64_8::try_from(b"-25").unwrap().mantissa(), -2500000000);
    assert_eq!(Id64_8::try_from(b"25.").unwrap().mantissa(), 2500000000);
    assert_eq!(Id64_8::try_from(b".5").unwrap().mantissa(), 50000000);
    assert_eq!(Id64_8::try_from(b"-.5").unwrap().mantissa(), -50000000);
    assert_eq!(Id64_8::try_from(b"0.2").unwrap().mantissa(), 20000000);
    assert_eq!(Id64_8::try_from(b"0.25").unwrap().mantissa(), 25000000);
    assert_eq!(Id64_8::try_from(b"-0.25").unwrap().mantissa(), -25000000);
  }
}

#[cfg(all(feature = "_bench", test))]
mod bench {
  use crate::fixed_decimal::Id64_8;
  use core::hint::black_box;

  const INSTANCES: &[&str] = &[
    "-0.",
    "00000000.00000000",
    "-0000.00001",
    "0000.0000123",
    "-0000000000.0001234",
    "000000.00012345",
    "-00000000234.56789012",
    "000123456.78901234",
    "-01234567890.12345678",
    ".1",
    "-1.0",
    "10.0",
    "-100.0",
    "100000000.0",
    "-1000000000.0",
    "10000000000.0",
    "-10000000000.0",
    "92233720368.54775807",
    "-92233720368.54775807",
    "9223372036.85477580",
    "-100100100.10010010",
    "1.01",
    "-1010101010.10101010",
    "1.1",
    "-11111111.11111111",
    "121212.12121212",
    "-123123123.12312312",
    "12.34",
    "-123.45",
    "1234.56",
    "-123456.7",
    "1234567.8",
    "-12345678.9",
    "123456789.0",
    "-1234567890.1",
    "12345678901.2",
    "-12345678901.2",
    "1234567890.12345678",
    "-1234567890.12345678",
    "12.7",
    "-1.28",
    "9223372036.85477581",
    "-9223372036.85477581",
    ".2",
    "-222222.22222222",
    "25.5",
    "-2.56",
    "28147497671.0655",
    "-28147497671.0655",
    "333333333.33333333",
    "-4.2",
    "4294967.295",
    "-429496729.6",
    "44444444.44444444",
    "-5555555555.55555555",
    "655.35",
    "-65.536",
    "66666666666.66666666",
    "-.7",
    "72057594037.927935",
    "-72057594037.927935",
    "7777777777.7777777",
    "-.8",
    "888888888.88888888",
    "-.9",
    "9090909090.90909090",
    "9.9",
    "-9.99",
    "999.9",
    "0.00000001",
    "-0.00000001",
    "0.00000010",
    "99999999.99999999",
    "-99999999.99999999",
    "+123.456",
    "0000000001.00000001",
    "-0000000001.00000001",
    "42",
    "-42",
    "00000000000000000000.0",
  ];

  #[bench]
  fn f32(bencher: &mut test::Bencher) {
    bencher.iter(|| {
      for elem in INSTANCES {
        let num: f32 = elem.parse().unwrap();
        let _ = black_box(num);
      }
    });
  }

  #[bench]
  fn f64(bencher: &mut test::Bencher) {
    bencher.iter(|| {
      for elem in INSTANCES {
        let num: f64 = elem.parse().unwrap();
        let _ = black_box(num);
      }
    });
  }

  #[bench]
  fn id64_8(bencher: &mut test::Bencher) {
    bencher.iter(|| {
      for elem in INSTANCES {
        let num = Id64_8::try_from(elem.as_bytes()).unwrap();
        let _ = black_box(num);
      }
    });
  }
}
