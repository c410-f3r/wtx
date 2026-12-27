//! Fixed-point decimal numbers.

extern crate serde;
extern crate serde_json;
extern crate wtx;

use wtx::num::dec::{Ud16_2, Ud16_2_Mantissa, Ud16_2_Num, Ud16_2_Str, Ud32_2};

fn main() -> wtx::Result<()> {
  let from_parts = Ud16_2::from_parts(2, 10)?;
  assert_eq!(from_parts.nstr(), "2.1");

  let from_pct = Ud32_2::from_pct(1)?;
  assert_eq!(from_pct.nstr(), "0.01");

  let from_str = Ud32_2::try_from("12.34")?;
  assert_eq!(from_str.mantissa(), 1234);

  let what_a_splendid_pie: WhatASplendidPie = serde_json::from_str(
    r#"{"pizza_pizza_pie":100,"every_minute_every_second":2.3,"buy_buy_buy_buy_buy":"4.56"}"#,
  )?;
  assert_eq!(what_a_splendid_pie.pizza_pizza_pie.nstr(), "1");
  assert_eq!(what_a_splendid_pie.every_minute_every_second.nstr(), "2.3");
  assert_eq!(what_a_splendid_pie.buy_buy_buy_buy_buy.nstr(), "4.56");

  Ok(())
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
struct WhatASplendidPie {
  pizza_pizza_pie: Ud16_2_Mantissa,
  every_minute_every_second: Ud16_2_Num,
  buy_buy_buy_buy_buy: Ud16_2_Str,
}

#[cfg(test)]
mod tests {
  use crate::wtx::num::{WrappingNum, dec::Ud8_2};
  use wtx::dec;

  #[test]
  fn wrapping_multiplication() {
    let num: Ud8_2 = dec!(1.28);
    assert_eq!(num.wrapping_mul(dec!(2)).nstr(), "0");
  }
}
