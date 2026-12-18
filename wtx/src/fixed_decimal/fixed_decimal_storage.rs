use crate::{codec::nstr::NStr, num::Integer};

/// Underlying number primitive used as storage.
pub trait FixedDecimalStorage: Integer + NStr {
  /// Instance with the minimum value in `i64`;
  const MIN_I64: i64;
  /// Instance with the maximum value in `u64`
  const MAX_U64: u64;
}

macro_rules! fixed_point_storage {
  ($( ($ty:ty, ($min:expr, $max:expr)) ),* $(,)?) => {
    $(
      impl FixedDecimalStorage for $ty {
        const MIN_I64: i64 = $min;
        const MAX_U64: u64 = $max;
      }
    )*
  };
}

fixed_point_storage!(
  // Signed
  (i8, (-128, 127)),
  (i16, (-32_768, 32_767)),
  (i32, (-2_147_483_648, 2_147_483_647)),
  (i64, (-9_223_372_036_854_775_808, 9_223_372_036_854_775_807)),
  // Unsigned
  (u8, (0, 255)),
  (u16, (0, 65_535)),
  (u32, (0, 4_294_967_295)),
  (u64, (0, 18_446_744_073_709_551_615))
);
