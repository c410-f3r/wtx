#![expect(non_camel_case_types, reason = "resembles a primitive")]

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

#[doc = doc!(signed, 32, 2)]
pub type id32_2 = FixedDecimal<i32, 2>;
#[doc = doc!(unsigned, 32, 2)]
pub type ud32_2 = FixedDecimal<u32, 2>;

#[doc = doc!(signed, 64, 8)]
pub type id64_8 = FixedDecimal<i64, 8>;
#[doc = doc!(unsigned, 64, 8)]
pub type ud64_8 = FixedDecimal<u64, 8>;
