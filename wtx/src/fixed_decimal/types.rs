#![expect(non_camel_case_types, reason = "codec aliases follow their underlying type names")]

macro_rules! doc {
  (signed, $bits:literal, $points:literal) => {
    concat!(
      "Signed decimal with a length of **",
      stringify!($bits),
      "** bits composed of **",
      stringify!($points),
      "** point(s)."
    )
  };
  (unsigned, $bits:literal, $points:literal) => {
    concat!(
      "Unsigned decimal with a length of **",
      stringify!($bits),
      "** bits composed of **",
      stringify!($points),
      "** point(s)."
    )
  };
}

macro_rules! fixed_decimal_ty {
  (
    $(
      (
        $base:ident,
        $mantissa:ident,
        $num:ident,
        $str:ident,
        $t:ty,
        $n:literal,
        $signedness:ident,
        $bits:literal
      )
    ),* $(,)?
  ) => {
    $(
      #[doc = doc!($signedness, $bits, $n)]
      pub type $base = FixedDecimal<$t, $n>;
      #[doc = concat!(stringify!($base), " encoded/decoded using its mantissa.")]
      pub type $mantissa = FixedDecimalMantissa<$t, $n>;
      #[doc = concat!(stringify!($base), " encoded/decoded as a number.")]
      pub type $num = FixedDecimalNum<$t, $n>;
      #[doc = concat!(stringify!($base), " encoded/decoded as a string.")]
      pub type $str = FixedDecimalStr<$t, $n>;
    )*
  };
}

use crate::fixed_decimal::{FixedDecimal, FixedDecimalMantissa, FixedDecimalNum, FixedDecimalStr};

fixed_decimal_ty!(
  (Id8_0, Id8_0_Mantissa, Id8_0_Num, Id8_0_Str, i8, 0, signed, 8),
  (Id8_1, Id8_1_Mantissa, Id8_1_Num, Id8_1_Str, i8, 1, signed, 8),
  (Id16_0, Id16_0_Mantissa, Id16_0_Num, Id16_0_Str, i16, 0, signed, 16),
  (Id16_1, Id16_1_Mantissa, Id16_1_Num, Id16_1_Str, i16, 1, signed, 16),
  (Id16_2, Id16_2_Mantissa, Id16_2_Num, Id16_2_Str, i16, 2, signed, 16),
  (Id32_0, Id32_0_Mantissa, Id32_0_Num, Id32_0_Str, i32, 0, signed, 32),
  (Id32_1, Id32_1_Mantissa, Id32_1_Num, Id32_1_Str, i32, 1, signed, 32),
  (Id32_2, Id32_2_Mantissa, Id32_2_Num, Id32_2_Str, i32, 2, signed, 32),
  (Id32_4, Id32_4_Mantissa, Id32_4_Num, Id32_4_Str, i32, 4, signed, 32),
  (Id32_6, Id32_6_Mantissa, Id32_6_Num, Id32_6_Str, i32, 6, signed, 32),
  (Id64_0, Id64_0_Mantissa, Id64_0_Num, Id64_0_Str, i64, 0, signed, 64),
  (Id64_1, Id64_1_Mantissa, Id64_1_Num, Id64_1_Str, i64, 1, signed, 64),
  (Id64_2, Id64_2_Mantissa, Id64_2_Num, Id64_2_Str, i64, 2, signed, 64),
  (Id64_4, Id64_4_Mantissa, Id64_4_Num, Id64_4_Str, i64, 4, signed, 64),
  (Id64_6, Id64_6_Mantissa, Id64_6_Num, Id64_6_Str, i64, 6, signed, 64),
  (Id64_8, Id64_8_Mantissa, Id64_8_Num, Id64_8_Str, i64, 8, signed, 64),
  (Id64_9, Id64_9_Mantissa, Id64_9_Num, Id64_9_Str, i64, 9, signed, 64),
  (Ud8_0, Ud8_0_Mantissa, Ud8_0_Num, Ud8_0_Str, u8, 0, unsigned, 8),
  (Ud8_1, Ud8_1_Mantissa, Ud8_1_Num, Ud8_1_Str, u8, 1, unsigned, 8),
  (Ud16_0, Ud16_0_Mantissa, Ud16_0_Num, Ud16_0_Str, u16, 0, unsigned, 16),
  (Ud16_1, Ud16_1_Mantissa, Ud16_1_Num, Ud16_1_Str, u16, 1, unsigned, 16),
  (Ud16_2, Ud16_2_Mantissa, Ud16_2_Num, Ud16_2_Str, u16, 2, unsigned, 16),
  (Ud32_0, Ud32_0_Mantissa, Ud32_0_Num, Ud32_0_Str, u32, 0, unsigned, 32),
  (Ud32_1, Ud32_1_Mantissa, Ud32_1_Num, Ud32_1_Str, u32, 1, unsigned, 32),
  (Ud32_2, Ud32_2_Mantissa, Ud32_2_Num, Ud32_2_Str, u32, 2, unsigned, 32),
  (Ud32_4, Ud32_4_Mantissa, Ud32_4_Num, Ud32_4_Str, u32, 4, unsigned, 32),
  (Ud32_6, Ud32_6_Mantissa, Ud32_6_Num, Ud32_6_Str, u32, 6, unsigned, 32),
  (Ud64_0, Ud64_0_Mantissa, Ud64_0_Num, Ud64_0_Str, u64, 0, unsigned, 64),
  (Ud64_1, Ud64_1_Mantissa, Ud64_1_Num, Ud64_1_Str, u64, 1, unsigned, 64),
  (Ud64_2, Ud64_2_Mantissa, Ud64_2_Num, Ud64_2_Str, u64, 2, unsigned, 64),
  (Ud64_4, Ud64_4_Mantissa, Ud64_4_Num, Ud64_4_Str, u64, 4, unsigned, 64),
  (Ud64_6, Ud64_6_Mantissa, Ud64_6_Num, Ud64_6_Str, u64, 6, unsigned, 64),
  (Ud64_8, Ud64_8_Mantissa, Ud64_8_Num, Ud64_8_Str, u64, 8, unsigned, 64),
  (Ud64_9, Ud64_9_Mantissa, Ud64_9_Num, Ud64_9_Str, u64, 9, unsigned, 64),
);
