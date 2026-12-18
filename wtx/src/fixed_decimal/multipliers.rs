use crate::{
  fixed_decimal::{FixedDecimal, FixedDecimalStorage, MAX_DECIMALS},
  misc::int_conv::i32i64,
};

impl<T, const N: usize> FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  pub(crate) const MULTIPLIER_PCT_I32: i32 = {
    assert!(N <= MAX_DECIMALS);
    #[expect(
      clippy::as_conversions,
      clippy::cast_possible_truncation,
      reason = "`i32` can hold the resulting number"
    )]
    let exp = N.checked_sub(2).unwrap() as u32;
    10i32.pow(exp)
  };
  pub(crate) const MULTIPLIER_PCT_U32: u32 = Self::MULTIPLIER_PCT_I32.cast_unsigned();
  pub(crate) const MULTIPLIER_PCT_I64: i64 = i32i64(Self::MULTIPLIER_PCT_I32);
  pub(crate) const MULTIPLIER_PCT_U64: u64 = Self::MULTIPLIER_PCT_I64.cast_unsigned();

  pub(crate) const MULTIPLIER_BPS_I32: i32 = {
    assert!(N <= MAX_DECIMALS);
    #[expect(
      clippy::as_conversions,
      clippy::cast_possible_truncation,
      reason = "`i32` can hold the resulting number"
    )]
    let exp = N.checked_sub(4).unwrap() as u32;
    10i32.pow(exp)
  };
  pub(crate) const MULTIPLIER_BPS_U32: u32 = Self::MULTIPLIER_BPS_I32.cast_unsigned();
  pub(crate) const MULTIPLIER_BPS_I64: i64 = i32i64(Self::MULTIPLIER_BPS_I32);
  pub(crate) const MULTIPLIER_BPS_U64: u64 = Self::MULTIPLIER_BPS_I64.cast_unsigned();

  pub(crate) fn multiplier() -> T {
    const {
      assert!(N <= MAX_DECIMALS);
      let mut scale = 1u64;
      let mut idx = 0;
      while idx < N {
        scale *= 10;
        idx += 1;
      }
      assert!(scale <= T::MAX_U64);
    }
    T::TEN.try_pow_u32(N.try_into().unwrap_or_default()).unwrap_or_default()
  }
}
