use crate::num::Num;

/// Abstracts over fallible arithmetic operations
pub trait TryingNum: Num {
  /// Performs the `+` operation.
  fn try_add(&self, rhs: Self) -> crate::Result<Self>;

  /// Performs the `/` operation.
  fn try_div(&self, rhs: Self) -> crate::Result<Self>;

  /// Base 10 logarithm.
  fn try_log10(&self) -> crate::Result<Self>;

  /// Performs the `*` operation.
  fn try_mul(&self, rhs: Self) -> crate::Result<Self>;

  /// Raises itself to an integer power.
  fn try_pow_i32(&self, exp: i32) -> crate::Result<Self>;

  /// Raises itself to an integer power.
  fn try_pow_u32(&self, exp: u32) -> crate::Result<Self>;

  /// Performs the `%` operation.
  fn try_rem(&self, rhs: Self) -> crate::Result<Self>;

  /// Square root.
  fn try_sqrt(&self) -> crate::Result<Self>;

  /// Performs the `-` operation.
  fn try_sub(&self, rhs: Self) -> crate::Result<Self>;
}
