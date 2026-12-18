use crate::num::Num;

/// Abstracts over saturating arithmetic operations
pub trait OverflowingNum: Num {
  /// Overflowing integer addition.
  #[must_use = must_use_itself_generic_doc!()]
  fn overflowing_add(self, rhs: Self) -> (Self, bool);

  /// Overflowing integer multiplication.
  #[must_use = must_use_itself_generic_doc!()]
  fn overflowing_mul(self, rhs: Self) -> (Self, bool);

  /// Overflowing integer subtraction.
  #[must_use = must_use_itself_generic_doc!()]
  fn overflowing_sub(self, rhs: Self) -> (Self, bool);
}
