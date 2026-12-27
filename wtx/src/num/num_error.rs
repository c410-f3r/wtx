/// Number error
#[derive(Clone, Copy, Debug)]
pub enum NumError {
  /// The result of an addition is greater than the underlying capacity
  AddOverflow,
  /// Division by zero or an overflow involving signed numbers
  DivOverflow,
  /// Invalid `i256` conversion
  InvalidI256Conversion,
  /// Invalid integer parts
  InvalidIntegerParts,
  /// Invalid `u256` conversion
  InvalidU256Conversion,
  /// The argument of the logarithm is lesser than `1`
  Log10Overflow,
  /// The result of a multiplication is greater than the underlying capacity
  MulOverflow,
  /// The result of a negation is outside the underlying capacity
  NegOverflow,
  /// The result of an exponentiation is greater than the underlying capacity
  PowI32Overflow,
  /// The result of an exponentiation is greater than the underlying capacity
  PowU32Overflow,
  /// Remainder by zero or an overflow involving signed numbers
  RemOverflow,
  /// The argument of the square root is negative
  SqrtOverflow,
  /// The result of a subtraction is lesser or greater than the underlying capacity
  SubOverflow,
}
