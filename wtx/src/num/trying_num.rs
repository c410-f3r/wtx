#[cfg(feature = "rust_decimal")]
use crate::num::ArithmeticError;
use crate::num::Num;
#[cfg(feature = "rust_decimal")]
use rust_decimal::MathematicalOps as _;

/// Abstracts over fallible arithmetic operations
pub trait TryingNum: Num {
  /// Performs the `+` operation.
  fn try_add(&self, rhs: Self) -> crate::Result<Self>;

  /// Performs the `/` operation.
  fn try_div(&self, rhs: Self) -> crate::Result<Self>;

  /// Performs the `*` operation.
  fn try_mul(&self, rhs: Self) -> crate::Result<Self>;

  /// Raises itself to an integer power.
  fn try_pow_i32(&self, exp: i32) -> crate::Result<Self>;

  /// Raises itself to an integer power.
  fn try_pow_u32(&self, exp: u32) -> crate::Result<Self>;

  /// Performs the `%` operation.
  fn try_rem(&self, rhs: Self) -> crate::Result<Self>;

  /// Performs the `-` operation.
  fn try_sub(&self, rhs: Self) -> crate::Result<Self>;
}

#[cfg(feature = "rust_decimal")]
impl TryingNum for rust_decimal::Decimal {
  #[inline]
  fn try_add(&self, rhs: rust_decimal::Decimal) -> crate::Result<Self> {
    Ok(self.checked_add(rhs).ok_or(ArithmeticError::AddOverflow)?)
  }

  #[inline]
  fn try_div(&self, rhs: rust_decimal::Decimal) -> crate::Result<Self> {
    Ok(self.checked_div(rhs).ok_or(ArithmeticError::DivOverflow)?)
  }

  #[inline]
  fn try_mul(&self, rhs: rust_decimal::Decimal) -> crate::Result<Self> {
    Ok(self.checked_mul(rhs).ok_or(ArithmeticError::MulOverflow)?)
  }

  #[inline]
  fn try_pow_i32(&self, exp: i32) -> crate::Result<Self> {
    Ok(self.checked_powi(exp.into()).ok_or(ArithmeticError::PowI32Overflow)?)
  }

  #[inline]
  fn try_pow_u32(&self, exp: u32) -> crate::Result<Self> {
    Ok(self.checked_powi(exp.into()).ok_or(ArithmeticError::PowU32Overflow)?)
  }

  #[inline]
  fn try_rem(&self, rhs: rust_decimal::Decimal) -> crate::Result<Self> {
    Ok(self.checked_rem(rhs).ok_or(ArithmeticError::RemOverflow)?)
  }

  #[inline]
  fn try_sub(&self, rhs: rust_decimal::Decimal) -> crate::Result<Self> {
    Ok(self.checked_sub(rhs).ok_or(ArithmeticError::SubOverflow)?)
  }
}
