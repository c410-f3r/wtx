/// Rounding strategy
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RoundingStrategy {
  /// Always rounds down.
  Down,
  /// Rounds down if the value =< 5, otherwise rounds up.
  RoundHalfDown,
  /// Rounds up if the value >= 5, otherwise rounds down.
  RoundHalfUp,
  /// Performs no rounding.
  Truncate,
  /// Always rounds up.
  Up,
}
