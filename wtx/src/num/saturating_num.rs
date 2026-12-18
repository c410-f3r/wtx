use crate::num::Num;

/// Abstracts over saturating arithmetic operations
pub trait SaturatingNum: Num {
  /// Saturating integer addition.
  #[must_use = must_use_itself_generic_doc!()]
  fn saturating_add(self, rhs: Self) -> Self;

  /// Saturating integer multiplication.
  #[must_use = must_use_itself_generic_doc!()]
  fn saturating_mul(self, rhs: Self) -> Self;

  /// Saturating integer subtraction.
  #[must_use = must_use_itself_generic_doc!()]
  fn saturating_sub(self, rhs: Self) -> Self;
}
