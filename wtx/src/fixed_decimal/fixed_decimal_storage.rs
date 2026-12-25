use crate::num::Integer;

/// Underlying number primitive used as storage.
pub trait FixedDecimalStorage: Integer {}

macro_rules! impl_fixed_decimal_storage {
  ($($ty:ty),* $(,)?) => {
    $(
      impl FixedDecimalStorage for $ty {}
    )*
  };
}

impl_fixed_decimal_storage!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128);
