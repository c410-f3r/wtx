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

use crate::fixed_decimal::FixedDecimal;

#[doc = doc!(signed, 8, 0)]
pub type Id8_0 = FixedDecimal<i8, 0>;
#[doc = doc!(unsigned, 8, 0)]
pub type Ud8_0 = FixedDecimal<u8, 0>;
#[doc = doc!(signed, 8, 1)]
pub type Id8_1 = FixedDecimal<i8, 1>;
#[doc = doc!(unsigned, 8, 1)]
pub type Ud8_1 = FixedDecimal<u8, 1>;

#[doc = doc!(signed, 16, 0)]
pub type Id16_0 = FixedDecimal<i16, 0>;
#[doc = doc!(unsigned, 16, 0)]
pub type Ud16_0 = FixedDecimal<u16, 0>;
#[doc = doc!(signed, 16, 1)]
pub type Id16_1 = FixedDecimal<i16, 1>;
#[doc = doc!(unsigned, 16, 1)]
pub type Ud16_1 = FixedDecimal<u16, 1>;
#[doc = doc!(signed, 16, 2)]
pub type Id16_2 = FixedDecimal<i16, 2>;
#[doc = doc!(unsigned, 16, 2)]
pub type Ud16_2 = FixedDecimal<u16, 2>;

#[doc = doc!(signed, 32, 0)]
pub type Id32_0 = FixedDecimal<i32, 0>;
#[doc = doc!(unsigned, 32, 0)]
pub type Ud32_0 = FixedDecimal<u32, 0>;
#[doc = doc!(signed, 32, 1)]
pub type Id32_1 = FixedDecimal<i32, 1>;
#[doc = doc!(unsigned, 32, 1)]
pub type Ud32_1 = FixedDecimal<u32, 1>;
#[doc = doc!(signed, 32, 2)]
pub type Id32_2 = FixedDecimal<i32, 2>;
#[doc = doc!(unsigned, 32, 2)]
pub type Ud32_2 = FixedDecimal<u32, 2>;
#[doc = doc!(signed, 32, 4)]
pub type Id32_4 = FixedDecimal<i32, 4>;
#[doc = doc!(unsigned, 32, 4)]
pub type Ud32_4 = FixedDecimal<u32, 4>;
#[doc = doc!(signed, 32, 6)]
pub type Id32_6 = FixedDecimal<i32, 6>;
#[doc = doc!(unsigned, 32, 6)]
pub type Ud32_6 = FixedDecimal<u32, 6>;

#[doc = doc!(signed, 64, 0)]
pub type Id64_0 = FixedDecimal<i64, 0>;
#[doc = doc!(unsigned, 64, 0)]
pub type Ud64_0 = FixedDecimal<u64, 0>;
#[doc = doc!(signed, 64, 1)]
pub type Id64_1 = FixedDecimal<i64, 1>;
#[doc = doc!(unsigned, 64, 1)]
pub type Ud64_1 = FixedDecimal<u64, 1>;
#[doc = doc!(signed, 64, 2)]
pub type Id64_2 = FixedDecimal<i64, 2>;
#[doc = doc!(unsigned, 64, 2)]
pub type Ud64_2 = FixedDecimal<u64, 2>;
#[doc = doc!(signed, 64, 4)]
pub type Id64_4 = FixedDecimal<i64, 4>;
#[doc = doc!(unsigned, 64, 4)]
pub type Ud64_4 = FixedDecimal<u64, 4>;
#[doc = doc!(signed, 64, 6)]
pub type Id64_6 = FixedDecimal<i64, 6>;
#[doc = doc!(unsigned, 64, 6)]
pub type Ud64_6 = FixedDecimal<u64, 6>;
#[doc = doc!(signed, 64, 8)]
pub type Id64_8 = FixedDecimal<i64, 8>;
#[doc = doc!(unsigned, 64, 8)]
pub type Ud64_8 = FixedDecimal<u64, 8>;
#[doc = doc!(signed, 64, 9)]
pub type Id64_9 = FixedDecimal<i64, 9>;
#[doc = doc!(unsigned, 64, 9)]
pub type Ud64_9 = FixedDecimal<u64, 9>;
