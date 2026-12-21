use crate::num::Num;

/// Abstracts over widening arithmetic operations.
//
// FIXME(STABLE): widening operations
pub trait WideningNum: Num {
  /// Larger numeric type capable of holding the result of widening operations.
  type Larger: Num;

  /// Converts `self` into [`Self::Larger`] without changing its value.
  #[must_use = must_use_itself_generic_doc!()]
  fn larger(self) -> Self::Larger;
}
