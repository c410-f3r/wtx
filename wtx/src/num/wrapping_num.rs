use crate::num::Num;

/// Abstracts over wrapping arithmetic operations
pub trait WrappingNum: Num {
  /// Wrapping (modular) absolute value.
  #[must_use = must_use_itself_generic_doc!()]
  fn wrapping_abs(self) -> Self;

  /// Wrapping (modular) addition.
  #[must_use = must_use_itself_generic_doc!()]
  fn wrapping_add(self, rhs: Self) -> Self;

  /// Wrapping (modular) multiplication.
  #[must_use = must_use_itself_generic_doc!()]
  fn wrapping_mul(self, rhs: Self) -> Self;

  /// Wrapping (modular) negation.
  #[must_use = must_use_itself_generic_doc!()]
  fn wrapping_neg(self) -> Self;

  /// Panic-free bitwise shift-left.
  #[must_use = must_use_itself_generic_doc!()]
  fn wrapping_shl(self, rhs: u32) -> Self;

  /// Panic-free bitwise shift-right.
  #[must_use = must_use_itself_generic_doc!()]
  fn wrapping_shr(self, rhs: u32) -> Self;

  /// Wrapping (modular) subtraction.
  #[must_use = must_use_itself_generic_doc!()]
  fn wrapping_sub(self, rhs: Self) -> Self;
}
