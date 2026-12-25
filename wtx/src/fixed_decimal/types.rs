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
  (Id8_2, Id8_2_Mantissa, Id8_2_Num, Id8_2_Str, i8, 2, signed, 8),
  (Id16_0, Id16_0_Mantissa, Id16_0_Num, Id16_0_Str, i16, 0, signed, 16),
  (Id16_1, Id16_1_Mantissa, Id16_1_Num, Id16_1_Str, i16, 1, signed, 16),
  (Id16_2, Id16_2_Mantissa, Id16_2_Num, Id16_2_Str, i16, 2, signed, 16),
  (Id16_3, Id16_3_Mantissa, Id16_3_Num, Id16_3_Str, i16, 3, signed, 16),
  (Id32_0, Id32_0_Mantissa, Id32_0_Num, Id32_0_Str, i32, 0, signed, 32),
  (Id32_1, Id32_1_Mantissa, Id32_1_Num, Id32_1_Str, i32, 1, signed, 32),
  (Id32_2, Id32_2_Mantissa, Id32_2_Num, Id32_2_Str, i32, 2, signed, 32),
  (Id32_3, Id32_3_Mantissa, Id32_3_Num, Id32_3_Str, i32, 3, signed, 32),
  (Id32_6, Id32_6_Mantissa, Id32_6_Num, Id32_6_Str, i32, 6, signed, 32),
  (Id32_9, Id32_9_Mantissa, Id32_9_Num, Id32_9_Str, i32, 9, signed, 32),
  (Id64_0, Id64_0_Mantissa, Id64_0_Num, Id64_0_Str, i64, 0, signed, 64),
  (Id64_1, Id64_1_Mantissa, Id64_1_Num, Id64_1_Str, i64, 1, signed, 64),
  (Id64_2, Id64_2_Mantissa, Id64_2_Num, Id64_2_Str, i64, 2, signed, 64),
  (Id64_3, Id64_3_Mantissa, Id64_3_Num, Id64_3_Str, i64, 3, signed, 64),
  (Id64_6, Id64_6_Mantissa, Id64_6_Num, Id64_6_Str, i64, 6, signed, 64),
  (Id64_9, Id64_9_Mantissa, Id64_9_Num, Id64_9_Str, i64, 9, signed, 64),
  (Id64_12, Id64_12_Mantissa, Id64_12_Num, Id64_12_Str, i64, 12, signed, 64),
  (Id64_15, Id64_15_Mantissa, Id64_15_Num, Id64_15_Str, i64, 15, signed, 64),
  (Id64_18, Id64_18_Mantissa, Id64_18_Num, Id64_18_Str, i64, 18, signed, 64),
  (Id128_0, Id128_0_Mantissa, Id128_0_Num, Id128_0_Str, i128, 0, signed, 128),
  (Id128_1, Id128_1_Mantissa, Id128_1_Num, Id128_1_Str, i128, 1, signed, 128),
  (Id128_2, Id128_2_Mantissa, Id128_2_Num, Id128_2_Str, i128, 2, signed, 128),
  (Id128_3, Id128_3_Mantissa, Id128_3_Num, Id128_3_Str, i128, 3, signed, 128),
  (Id128_6, Id128_6_Mantissa, Id128_6_Num, Id128_6_Str, i128, 6, signed, 128),
  (Id128_9, Id128_9_Mantissa, Id128_9_Num, Id128_9_Str, i128, 9, signed, 128),
  (Id128_12, Id128_12_Mantissa, Id128_12_Num, Id128_12_Str, i128, 12, signed, 128),
  (Id128_15, Id128_15_Mantissa, Id128_15_Num, Id128_15_Str, i128, 15, signed, 128),
  (Id128_18, Id128_18_Mantissa, Id128_18_Num, Id128_18_Str, i128, 18, signed, 128),
  (Ud8_0, Ud8_0_Mantissa, Ud8_0_Num, Ud8_0_Str, u8, 0, unsigned, 8),
  (Ud8_1, Ud8_1_Mantissa, Ud8_1_Num, Ud8_1_Str, u8, 1, unsigned, 8),
  (Ud8_2, Ud8_2_Mantissa, Ud8_2_Num, Ud8_2_Str, u8, 2, unsigned, 8),
  (Ud16_0, Ud16_0_Mantissa, Ud16_0_Num, Ud16_0_Str, u16, 0, unsigned, 16),
  (Ud16_1, Ud16_1_Mantissa, Ud16_1_Num, Ud16_1_Str, u16, 1, unsigned, 16),
  (Ud16_2, Ud16_2_Mantissa, Ud16_2_Num, Ud16_2_Str, u16, 2, unsigned, 16),
  (Ud16_3, Ud16_3_Mantissa, Ud16_3_Num, Ud16_3_Str, u16, 3, unsigned, 16),
  (Ud32_0, Ud32_0_Mantissa, Ud32_0_Num, Ud32_0_Str, u32, 0, unsigned, 32),
  (Ud32_1, Ud32_1_Mantissa, Ud32_1_Num, Ud32_1_Str, u32, 1, unsigned, 32),
  (Ud32_2, Ud32_2_Mantissa, Ud32_2_Num, Ud32_2_Str, u32, 2, unsigned, 32),
  (Ud32_3, Ud32_3_Mantissa, Ud32_3_Num, Ud32_3_Str, u32, 3, unsigned, 32),
  (Ud32_6, Ud32_6_Mantissa, Ud32_6_Num, Ud32_6_Str, u32, 6, unsigned, 32),
  (Ud32_9, Ud32_9_Mantissa, Ud32_9_Num, Ud32_9_Str, u32, 9, unsigned, 32),
  (Ud64_0, Ud64_0_Mantissa, Ud64_0_Num, Ud64_0_Str, u64, 0, unsigned, 64),
  (Ud64_1, Ud64_1_Mantissa, Ud64_1_Num, Ud64_1_Str, u64, 1, unsigned, 64),
  (Ud64_2, Ud64_2_Mantissa, Ud64_2_Num, Ud64_2_Str, u64, 2, unsigned, 64),
  (Ud64_3, Ud64_3_Mantissa, Ud64_3_Num, Ud64_3_Str, u64, 3, unsigned, 64),
  (Ud64_6, Ud64_6_Mantissa, Ud64_6_Num, Ud64_6_Str, u64, 6, unsigned, 64),
  (Ud64_9, Ud64_9_Mantissa, Ud64_9_Num, Ud64_9_Str, u64, 9, unsigned, 64),
  (Ud64_12, Ud64_12_Mantissa, Ud64_12_Num, Ud64_12_Str, u64, 12, unsigned, 64),
  (Ud64_15, Ud64_15_Mantissa, Ud64_15_Num, Ud64_15_Str, u64, 15, unsigned, 64),
  (Ud64_18, Ud64_18_Mantissa, Ud64_18_Num, Ud64_18_Str, u64, 18, unsigned, 64),
  (Ud128_0, Ud128_0_Mantissa, Ud128_0_Num, Ud128_0_Str, u128, 0, unsigned, 128),
  (Ud128_1, Ud128_1_Mantissa, Ud128_1_Num, Ud128_1_Str, u128, 1, unsigned, 128),
  (Ud128_2, Ud128_2_Mantissa, Ud128_2_Num, Ud128_2_Str, u128, 2, unsigned, 128),
  (Ud128_3, Ud128_3_Mantissa, Ud128_3_Num, Ud128_3_Str, u128, 3, unsigned, 128),
  (Ud128_6, Ud128_6_Mantissa, Ud128_6_Num, Ud128_6_Str, u128, 6, unsigned, 128),
  (Ud128_9, Ud128_9_Mantissa, Ud128_9_Num, Ud128_9_Str, u128, 9, unsigned, 128),
  (Ud128_12, Ud128_12_Mantissa, Ud128_12_Num, Ud128_12_Str, u128, 12, unsigned, 128),
  (Ud128_15, Ud128_15_Mantissa, Ud128_15_Num, Ud128_15_Str, u128, 15, unsigned, 128),
  (Ud128_18, Ud128_18_Mantissa, Ud128_18_Num, Ud128_18_Str, u128, 18, unsigned, 128),
);
