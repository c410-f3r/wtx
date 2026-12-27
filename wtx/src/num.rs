//! Numeric abstractions

pub mod dec;
mod i256;
pub(crate) mod int_conv;
mod integer;
mod macros;
mod num_error;
mod num_len;
mod overflowing_num;
mod saturating_num;
mod signed_integer;
mod trying_num;
mod u256;
mod unsigned_integer;
mod usize;
mod wide256;
mod widening_num;
mod wrapping_num;

use crate::misc::LeaseMut;
use core::fmt::Display;
pub use i256::I256;
pub use integer::Integer;
pub use num_error::NumError;
pub use num_len::NumLen;
pub use overflowing_num::OverflowingNum;
pub use saturating_num::SaturatingNum;
pub use signed_integer::SignedInteger;
pub use trying_num::TryingNum;
pub use u256::U256;
pub use unsigned_integer::UnsignedInteger;
pub use usize::Usize;
pub use widening_num::WideningNum;
pub use wrapping_num::WrappingNum;

/// Numeric abstraction
pub trait Num: Copy + Default + Display + PartialEq + PartialOrd + Sized {
  /// An instance representing the minimum allowed value.
  const MIN: Self;
  /// An instance representing `0`.
  const ZERO: Self;
  /// An instance representing `1`.
  const ONE: Self;
  /// An instance representing `2`.
  const TWO: Self;
  /// An instance representing `3`.
  const THREE: Self;
  /// An instance representing `4`.
  const FOUR: Self;
  /// An instance representing `5`.
  const FIVE: Self;
  /// An instance representing `6`.
  const SIX: Self;
  /// An instance representing `7`.
  const SEVEN: Self;
  /// An instance representing `8`.
  const EIGHT: Self;
  /// An instance representing `9`.
  const NINE: Self;
  /// An instance representing `10`.
  const TEN: Self;
  /// A constant representing `100`.
  const ONE_HUNDRED: Self;
  /// An instance representing `1_000`, if supported.
  const ONE_THOUSAND: Option<Self>;
  /// An instance representing `10_000`, if supported.
  const TEN_THOUSAND: Option<Self>;
  /// An instance representing `100_000`, if supported.
  const ONE_HUNDRED_THOUSAND: Option<Self>;
  /// An instance representing `1_000_000`, if supported.
  const ONE_MILLION: Option<Self>;
  /// An instance representing `10_000_000`, if supported.
  const TEN_MILLION: Option<Self>;
  /// An instance representing `100_000_000`, if supported.
  const ONE_HUNDRED_MILLION: Option<Self>;
  /// An instance representing `1_000_000_000`, if supported.
  const ONE_BILLION: Option<Self>;
  /// An instance representing the maximum allowed value.
  const MAX: Self;

  /// The number of bits needed to represent the largest instance.
  const BITS_LEN: u16;
  /// The size in bytes needed to represent the largest instance.
  const BYTES_LEN: u8;
  /// Whether the number type is signed.
  const IS_SIGNED: bool;
  /// Maximum number of digits.
  const MAX_DIGITS: usize = Self::STR_CAP - if Self::IS_SIGNED { 1 } else { 0 };
  /// See [`NumLen`].
  const NUM_LEN: NumLen;
  /// The length used to represent the largest number of this type as a string.
  const STR_CAP: usize;

  /// Array of bytes that compose this number. Has a length of [`Self::BYTES_LEN`].
  //
  // FIXME(STABLE): Use constant array
  type Array: Default + LeaseMut<[u8]>;

  /// Returns the memory representation of this integer as a byte array in little-endian byte order.
  fn from_le_bytes(array: Self::Array) -> Self;

  /// Whether the value is negative.
  fn is_sign_negative(self) -> bool;

  /// Whether the value is positive.
  fn is_sign_positive(self) -> bool;

  /// Returns the memory representation of this integer as a byte array in little-endian byte order.
  fn to_le_bytes(self) -> Self::Array;
}
