//! Numeric string

use crate::{
  collections::ArrayStrU8,
  misc::AsciiGraphic,
  num::{Integer, Num as _, TryingNum as _},
};
use core::ops::ControlFlow;

/// Array string that can store integers composed by `8` bits.
pub type NStr8 = ArrayStrU8<5>;
/// Array string that can store integers composed by `16` bits.
pub type NStr16 = ArrayStrU8<7>;
/// Array string that can store integers composed by `32` bits.
pub type NStr32 = ArrayStrU8<12>;
/// Array string that can store integers composed by `64` bits.
pub type NStr64 = ArrayStrU8<21>;
/// Array string that can store integers composed by `128` bits.
pub type NStr128 = ArrayStrU8<41>;
/// Array string that can store integers composed by `256` bits.
pub type NStr256 = ArrayStrU8<79>;

/// Formatting options for number-to-string conversion.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct NStrBuilder {
  /// Fill byte and its minimum width for padding.
  pub pad: Option<(AsciiGraphic, u8)>,
  /// Separator character and its digit position from the right.
  pub sep: Option<(AsciiGraphic, u8)>,
}

impl NStrBuilder {
  /// Creates the associated numeric string based on the inner parameters.
  #[inline]
  pub fn build<T, const CAP: usize>(self, value: T) -> ArrayStrU8<CAP>
  where
    T: Integer,
  {
    let (fill, width) = self.pad.unwrap_or((AsciiGraphic::ZERO, 0));
    nstr(fill, self.sep, value, width)
  }

  /// New empty instance.
  #[inline]
  pub const fn new() -> Self {
    Self { pad: None, sep: None }
  }

  /// Sets the fill byte and minimum width for padding.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn pad(mut self, fill: AsciiGraphic, width: u8) -> Self {
    self.pad = Some((fill, width));
    self
  }

  /// Sets the separator character and its digit position from the right.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn sep(mut self, char: AsciiGraphic, pos: u8) -> Self {
    self.sep = Some((char, pos));
    self
  }
}

#[inline(always)]
fn iteration<T, const CAP: usize>(
  buffer: &mut [u8; CAP],
  cap_u8: u8,
  idx: &mut u8,
  local_idx: u8,
  unsigned_abs: &mut T::Unsigned,
) -> ControlFlow<()>
where
  T: Integer,
{
  *idx = cap_u8.wrapping_sub(local_idx);
  let Some(num) = buffer.get_mut(usize::from(*idx)) else {
    return ControlFlow::Break(());
  };
  let rem = unsigned_abs.try_rem(T::Unsigned::TEN).unwrap_or_default();
  let rem_u8: u8 = rem.try_into().unwrap_or_default();
  *num = rem_u8.wrapping_add(b'0');
  *unsigned_abs = unsigned_abs.try_div(T::Unsigned::TEN).unwrap_or_default();
  if *unsigned_abs == T::Unsigned::ZERO {
    return ControlFlow::Break(());
  }
  ControlFlow::Continue(())
}

fn nstr<const CAP: usize, T>(
  fill: AsciiGraphic,
  sep: Option<(AsciiGraphic, u8)>,
  value: T,
  width: u8,
) -> ArrayStrU8<CAP>
where
  T: Integer,
{
  const {
    assert!(CAP >= T::STR_CAP);
  }
  let cap_u8: u8 = CAP.try_into().unwrap_or(255);
  let is_neg = value.is_sign_negative();
  let mut unsigned_abs = value.unsigned_abs();
  let mut buffer = [fill.as_u8(); CAP];
  let mut idx = cap_u8;
  let mut iter = 1..=cap_u8;
  let mut written_sep = None;
  if let Some((sep_ascii, sep_pos @ 1..=255)) = sep {
    for local_idx in iter.by_ref().take(usize::from(sep_pos)) {
      let _cf = iteration::<T, _>(&mut buffer, cap_u8, &mut idx, local_idx, &mut unsigned_abs);
    }
    if let Some(local_idx) = iter.next() {
      idx = cap_u8.wrapping_sub(local_idx);
      if let Some(num) = buffer.get_mut(usize::from(idx)) {
        *num = sep_ascii.into();
        written_sep = Some(sep_ascii);
      }
    }
  }
  for local_idx in iter {
    if iteration::<T, _>(&mut buffer, cap_u8, &mut idx, local_idx, &mut unsigned_abs).is_break() {
      break;
    }
  }
  let mut len = cap_u8.wrapping_sub(idx);
  len = len.max(width);
  if T::IS_SIGNED && is_neg {
    len = len.saturating_add(1);
  }
  len = len.min(cap_u8);
  idx = cap_u8.wrapping_sub(len);
  if T::IS_SIGNED
    && is_neg
    && let Some(sign) = buffer.get_mut(usize::from(idx))
  {
    *sign = b'-';
  }
  buffer.copy_within(usize::from(idx).., 0);
  if let Some(sep_ascii) = written_sep {
    while let Some([.., b'0']) = buffer.get(..usize::from(len)) {
      len = len.wrapping_sub(1);
    }
    if let Some([.., last]) = buffer.get(..usize::from(len))
      && *last == sep_ascii.as_u8()
    {
      len = len.wrapping_sub(1);
    }
  }
  // SAFETY: Numbers, ASCII fill, and AsciiGraphic separators are all valid ASCII (valid UTF-8).
  unsafe { ArrayStrU8::from_parts_unchecked(buffer, Some(len)) }
}

macro_rules! create_functions {
  ($(($fn_name:ident, $ret_ty:ident)),* $(,)?) => {
    $(
      #[doc = concat!("Transforms a number into a [`", stringify!($ret_ty), "`].")]
      #[inline(always)]
      pub fn $fn_name<T>(value: T) -> $ret_ty
      where
        T: Integer
      {
        nstr(AsciiGraphic::ZERO, None, value, 0)
      }
    )*
  };
}

create_functions!(
  (nstr8, NStr8),
  (nstr16, NStr16),
  (nstr32, NStr32),
  (nstr64, NStr64),
  (nstr128, NStr128),
  (nstr256, NStr256),
);

#[cfg(test)]
mod tests {
  use crate::{
    codec::nstr::{NStrBuilder, nstr8, nstr16, nstr32, nstr64},
    misc::AsciiGraphic,
  };

  #[test]
  fn edge_cases() {
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(5i32), "0.05");
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(-5i32), "-0.05");
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(0i32), "0");
    assert_eq!(
      NStrBuilder::new().pad(AsciiGraphic::ZERO, 6).sep(AsciiGraphic::DOT, 2).build::<_, 12>(-5i32),
      "-000.05"
    );
  }

  #[test]
  fn pad() {
    assert_eq!(NStrBuilder::new().pad(AsciiGraphic::ZERO, 4).build::<_, 7>(5i16), "0005");
    assert_eq!(NStrBuilder::new().pad(AsciiGraphic::ZERO, 4).build::<_, 7>(-5i16), "-0005");
    assert_eq!(NStrBuilder::new().pad(AsciiGraphic::ZERO, 3).build::<_, 7>(0i16), "000");
    assert_eq!(NStrBuilder::new().pad(AsciiGraphic::ZERO, 2).build::<_, 7>(1234i16), "1234");
    assert_eq!(NStrBuilder::new().pad(AsciiGraphic::ZERO, 5).build::<_, 7>(-1234i16), "-01234");
  }

  #[test]
  fn sep() {
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(1234567i32), "12345.67");
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(1234500i32), "12345");
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(100000i32), "1000");
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(1234510i32), "12345.1");
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(1234501i32), "12345.01");
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 2).build::<_, 12>(-200i32), "-2");
    assert_eq!(NStrBuilder::new().sep(AsciiGraphic::DOT, 0).build::<_, 12>(10i32), "10");
  }

  #[test]
  fn signed() {
    assert_eq!(nstr8(127i8), "127");
    assert_eq!(nstr8(12i8), "12");
    assert_eq!(nstr8(-0i8), "0");
    assert_eq!(nstr8(-12i8), "-12");
    assert_eq!(nstr8(-128i8), "-128");

    assert_eq!(nstr16(32767i16), "32767");
    assert_eq!(nstr16(3276i16), "3276");
    assert_eq!(nstr16(12i16), "12");
    assert_eq!(nstr16(-0i16), "0");
    assert_eq!(nstr16(-12i16), "-12");
    assert_eq!(nstr16(-3276i16), "-3276");
    assert_eq!(nstr16(-32768i16), "-32768");

    assert_eq!(nstr32(2147483647i32), "2147483647");
    assert_eq!(nstr32(214748364i32), "214748364");
    assert_eq!(nstr32(12i32), "12");
    assert_eq!(nstr32(-0i32), "0");
    assert_eq!(nstr32(-12i32), "-12");
    assert_eq!(nstr32(-214748364i32), "-214748364");
    assert_eq!(nstr32(-2147483648i32), "-2147483648");

    assert_eq!(nstr64(9223372036854775807i64), "9223372036854775807");
    assert_eq!(nstr64(922337203685477580i64), "922337203685477580");
    assert_eq!(nstr64(12i64), "12");
    assert_eq!(nstr64(-0i64), "0");
    assert_eq!(nstr64(-12i64), "-12");
    assert_eq!(nstr64(-922337203685477580i64), "-922337203685477580");
    assert_eq!(nstr64(-9223372036854775808i64), "-9223372036854775808");
  }

  #[test]
  fn unsigned() {
    assert_eq!(nstr8(0u8), "0");
    assert_eq!(nstr8(12u8), "12");
    assert_eq!(nstr8(255u8), "255");

    assert_eq!(nstr16(0u16), "0");
    assert_eq!(nstr16(12u16), "12");
    assert_eq!(nstr16(6553u16), "6553");
    assert_eq!(nstr16(65535u16), "65535");

    assert_eq!(nstr32(0u32), "0");
    assert_eq!(nstr32(12u32), "12");
    assert_eq!(nstr32(429496729u32), "429496729");
    assert_eq!(nstr32(4294967295u32), "4294967295");

    assert_eq!(nstr64(0u64), "0");
    assert_eq!(nstr64(12u64), "12");
    assert_eq!(nstr64(1844674407370955161u64), "1844674407370955161");
    assert_eq!(nstr64(18446744073709551615u64), "18446744073709551615");
  }
}
