use crate::fixed_decimal::{FixedDecimal, FixedDecimalStorage, MAX_DECIMALS};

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

  #[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "`u64` can hold the resulting number"
  )]
  pub(crate) const INTEGER_MULTIPLIER_PCT_U64: u64 = {
    let exp = N.checked_sub(2).unwrap() as u32;
    10u64.pow(exp)
  };

  #[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "`u64` can hold the resulting number"
  )]
  pub(crate) const INTEGER_MULTIPLIER_BPS_U64: u64 = {
    let exp = N.checked_sub(4).unwrap() as u32;
    10u64.pow(exp)
  };

  // FIXME(STABLE): Transform into a constant and then create a **method** with the same name.
  pub(crate) fn integer_multiplier() -> T {
    const {
      let _ = Self::CHECK_AND_RET_MULTIPLIER_U64;
    }
    T::try_from(Self::INTEGER_MULTIPLIER_U64).unwrap_or_default()
  }

  #[expect(clippy::as_conversions, reason = "`u64` always fits in `u128`")]
  const CHECK_AND_RET_MULTIPLIER_U64: u64 = {
    assert!(N <= MAX_DECIMALS);
    let mut counter = 0;
    let mut multiplier = 1u64;
    while counter < N {
      multiplier *= 10;
      counter += 1;
    }
    assert!(multiplier as u128 <= T::MAX_U128);
    multiplier
  };
}
