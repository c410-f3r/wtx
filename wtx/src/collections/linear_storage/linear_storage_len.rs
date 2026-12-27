// `Usize` only permits platforms with pointer sizes of 32bits or 64bits.

// Rust requires a minimum pointer size of `u16`, therefore, it is safe to use the full length.
macro_rules! u8_cap {
  () => {
    255
  };
}
// `WTX` requires a minimum pointer size of `u32`, therefore, it is safe to use the full length.
macro_rules! u16_cap {
  () => {
    65_535
  };
}
macro_rules! u32_cap {
  () => {
    cfg_select! {
      target_pointer_width = "64" => 4_294_967_295,
      _ => 2_147_483_647,
    }
  };
}
#[cfg(target_pointer_width = "64")]
macro_rules! u64_cap {
  () => {
    9_223_372_036_854_775_807
  };
}
macro_rules! usize_cap {
  () => {
    cfg_select! {
      target_pointer_width = "64" => 9_223_372_036_854_775_807,
      _ => 2_147_483_647,
    }
  };
}

use crate::{
  collections::CollectionsError,
  num::{Integer, Usize},
};

/// Determines how many elements can be stored in a linear collection.
pub trait LinearStorageLen: Integer {
  /// The maximum number of allowed elements.
  const UPPER_BOUND: Self;
  /// The maximum number of allowed elements as `usize`.
  const UPPER_BOUND_USIZE: usize;

  /// Tries to create a new instance from a `usize` primitive.
  fn from_usize(num: usize) -> crate::Result<Self>;

  /// Converts itself into `usize`.
  fn usize(self) -> usize;
}

macro_rules! impl_linear_storage_len {
  (
    $ty:ty,
    $bits:expr,
    $upper_bound:expr,
    $array:ty,
    $to_usize:expr $(,)?
  ) => {
    impl LinearStorageLen for $ty {
      const UPPER_BOUND: Self = $upper_bound;
      const UPPER_BOUND_USIZE: usize = $upper_bound;

      #[inline]
      fn from_usize(num: usize) -> crate::Result<Self> {
        if num > Self::UPPER_BOUND_USIZE {
          return Err(CollectionsError::LinearStorageLenOverflow.into());
        }
        Ok(num.try_into()?)
      }

      #[inline]
      fn usize(self) -> usize {
        ($to_usize)(self)
      }
    }
  };
}

impl_linear_storage_len!(u8, 8, u8_cap!(), [u8; 1], |n: u8| n.into());
impl_linear_storage_len!(u16, 16, u16_cap!(), [u8; 2], |n: u16| n.into());
impl_linear_storage_len!(u32, 32, u32_cap!(), [u8; 4], |n: u32| *Usize::from(n));
#[cfg(target_pointer_width = "64")]
impl_linear_storage_len!(u64, 64, u64_cap!(), [u8; 8], |n: u64| *Usize::from(n));
impl_linear_storage_len!(
  usize,
  if cfg!(target_pointer_width = "64") { 64 } else { 32 },
  usize_cap!(),
  [u8; u8usize(usize::BYTES)],
  |n: usize| n
);
