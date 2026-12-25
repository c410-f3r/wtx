//! 256-bit integers

#![no_main]

use crypto_bigint::{CheckedAdd, CheckedDiv, CheckedMul, CheckedSub, CtOption, Encoding};
use wtx::num::{I256, Integer, U256};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
  let Some((lhs_array, rest0)) = data.split_first_chunk::<32>() else {
    return;
  };
  let Some((rhs_array, _rest1)) = rest0.split_first_chunk::<32>() else {
    return;
  };
  check_arithmetics::<crypto_bigint::I256, I256>(*lhs_array, *rhs_array);
  check_arithmetics::<crypto_bigint::U256, U256>(*lhs_array, *rhs_array);
});

fn check_arithmetics<CBI, WTX>(lhs_array: [u8; 32], rhs_array: [u8; 32])
where
  CBI: CheckedAdd + CheckedDiv + CheckedMul + CheckedSub + Encoding,
  CBI::Repr: From<[u8; 32]>,
  WTX: Integer<Array = [u8; 32]>,
{
  let lhs_wtx = WTX::from_le_bytes(lhs_array);
  let rhs_wtx = WTX::from_le_bytes(rhs_array);

  let lhs_cbi = CBI::from_le_bytes(lhs_array.into());
  let rhs_cbi = CBI::from_le_bytes(rhs_array.into());

  check_rslt(lhs_cbi.checked_add(&rhs_cbi), lhs_wtx.try_add(rhs_wtx));
  check_rslt(lhs_cbi.checked_div(&rhs_cbi), lhs_wtx.try_div(rhs_wtx));
  check_rslt(lhs_cbi.checked_mul(&rhs_cbi), lhs_wtx.try_mul(rhs_wtx));
  check_rslt(lhs_cbi.checked_sub(&rhs_cbi), lhs_wtx.try_sub(rhs_wtx));
}

fn check_rslt<CBI, WTX>(cbi_rslt: CtOption<CBI>, wtx_rslt: wtx::Result<WTX>)
where
  CBI: Encoding,
  WTX: Integer<Array = [u8; 32]>,
{
  if let Ok(elem) = wtx_rslt {
    assert_eq!(elem.to_le_bytes().as_slice(), cbi_rslt.unwrap().to_le_bytes().as_ref());
  } else {
    assert!(cbi_rslt.is_none().to_bool());
  }
}
