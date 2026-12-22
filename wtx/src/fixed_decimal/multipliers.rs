use crate::{
  fixed_decimal::{FixedDecimal, FixedDecimalStorage, MAX_DECIMALS},
  misc::int_conv::i32i64,
};

impl<T, const N: usize> FixedDecimal<T, N>
where
  T: FixedDecimalStorage,
{
  /// The multiplier used to evaluate the integer part. For example, if `N = 4` then integer
  /// multiplier is `10^4 = 10000`.
  pub const INTEGER_MULTIPLIER_U64: u64 = Self::CHECK_AND_RET_MULTIPLIER_U64;

  pub(crate) const CHECK: () = {
    let _ = Self::CHECK_AND_RET_MULTIPLIER_U64;
  };

  pub(crate) const INTEGER_MULTIPLIER_PCT_I32: i32 = {
    const {
      let _ = Self::CHECK_AND_RET_MULTIPLIER_U64;
    }
    #[expect(
      clippy::as_conversions,
      clippy::cast_possible_truncation,
      reason = "`i32` can hold the resulting number"
    )]
    let exp = N.checked_sub(2).unwrap() as u32;
    10i32.pow(exp)
  };
  pub(crate) const INTEGER_MULTIPLIER_PCT_U32: u32 =
    Self::INTEGER_MULTIPLIER_PCT_I32.cast_unsigned();
  pub(crate) const INTEGER_MULTIPLIER_PCT_I64: i64 = i32i64(Self::INTEGER_MULTIPLIER_PCT_I32);
  pub(crate) const INTEGER_MULTIPLIER_PCT_U64: u64 =
    Self::INTEGER_MULTIPLIER_PCT_I64.cast_unsigned();

  pub(crate) const INTEGER_MULTIPLIER_BPS_I32: i32 = {
    const {
      let _ = Self::CHECK_AND_RET_MULTIPLIER_U64;
    }
    #[expect(
      clippy::as_conversions,
      clippy::cast_possible_truncation,
      reason = "`i32` can hold the resulting number"
    )]
    let exp = N.checked_sub(4).unwrap() as u32;
    10i32.pow(exp)
  };
  pub(crate) const INTEGER_MULTIPLIER_BPS_U32: u32 =
    Self::INTEGER_MULTIPLIER_BPS_I32.cast_unsigned();
  pub(crate) const INTEGER_MULTIPLIER_BPS_I64: i64 = i32i64(Self::INTEGER_MULTIPLIER_BPS_I32);
  pub(crate) const INTEGER_MULTIPLIER_BPS_U64: u64 =
    Self::INTEGER_MULTIPLIER_BPS_I64.cast_unsigned();

  // FIXME(STABLE): transform into a constant and then create a **method** with the same name.
  pub(crate) fn integer_multiplier() -> T {
    const {
      let _ = Self::CHECK_AND_RET_MULTIPLIER_U64;
    }
    T::TEN.try_pow_u32(N.try_into().unwrap_or_default()).unwrap_or_default()
  }

  const CHECK_AND_RET_MULTIPLIER_U64: u64 = {
    assert!(N <= MAX_DECIMALS);
    let mut scale = 1u64;
    let mut idx = 0;
    while idx < N {
      scale *= 10;
      idx += 1;
    }
    assert!(scale <= T::MAX_U64);
    scale
  };
}
