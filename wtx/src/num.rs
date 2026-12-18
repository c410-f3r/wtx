//! Numeric abstractions

mod arithmetic_error;
mod integer;
mod macros;
mod overflowing_num;
mod saturating_num;
mod trying_num;
mod unsigned_integer;
mod wrapping_num;

use crate::misc::LeaseMut;
pub use arithmetic_error::ArithmeticError;
use core::fmt::Display;
pub use integer::Integer;
pub use overflowing_num::OverflowingNum;
pub use saturating_num::SaturatingNum;
pub use trying_num::TryingNum;
pub use unsigned_integer::UnsignedInteger;
pub use wrapping_num::WrappingNum;

/// Numeric abstraction
pub trait Num: Copy + Default + Display + PartialEq + PartialOrd + Sized {
  /// The number of bits needed to represent the largest instance.
  const BITS_LEN: u8;
  /// The size in bytes needed to represent the largest instance.
  const BYTES_LEN: u8;
  /// Whether the number type is signed.
  const IS_SIGNED: bool;
  /// Instead with the maximum allowed value.
  const MAX: Self;
  /// Maximum number of digits that can be safely parsed using wrapping arithmetic.
  const MAX_DIGITS: usize = Self::STR_CAP - if Self::IS_SIGNED { 1 } else { 0 };
  /// Instead with the minimum allowed value.
  const MIN: Self;
  /// Instance that represents the number one.
  const ONE: Self;
  /// The length used to represent the largest number of this type as a string.
  const STR_CAP: usize;
  /// Instance that represents the number ten.
  const TEN: Self;
  /// Instance that represents the number two.
  const TWO: Self;
  /// Instance that represents the number zero.
  const ZERO: Self;

  /// Array of bytes that compose this number. Has a length of [`Self::BYTES_LEN`].
  //
  // FIXME(STABLE): Use constant array
  type Array: Default + LeaseMut<[u8]>;

  /// Returns the memory representation of this integer as a byte array in little-endian byte order.
  fn from_le_bytes(array: Self::Array) -> Self;

  /// Returns the memory representation of this integer as a byte array in little-endian byte order.
  fn to_le_bytes(self) -> Self::Array;

  /// Whether the value is negative.
  fn is_sign_negative(self) -> bool;
}

#[cfg(feature = "rust_decimal")]
impl Num for rust_decimal::Decimal {
  const BITS_LEN: u8 = 128;
  const BYTES_LEN: u8 = 16;
  const IS_SIGNED: bool = true;
  const MAX: Self = rust_decimal::Decimal::MAX;
  const MIN: Self = rust_decimal::Decimal::MIN;
  const ONE: Self = rust_decimal::Decimal::ONE;
  const STR_CAP: usize = 31;
  const TEN: Self = rust_decimal::Decimal::TEN;
  const TWO: Self = rust_decimal::Decimal::TWO;
  const ZERO: Self = rust_decimal::Decimal::ZERO;

  type Array = [u8; 16];

  #[inline]
  fn from_le_bytes(array: Self::Array) -> Self {
    rust_decimal::Decimal::deserialize(array)
  }

  #[inline]
  fn to_le_bytes(self) -> Self::Array {
    self.serialize()
  }

  #[inline]
  fn is_sign_negative(self) -> bool {
    rust_decimal::Decimal::is_sign_negative(&self)
  }
}
