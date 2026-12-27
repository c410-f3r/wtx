/// Fixed decimal error
#[derive(Clone, Copy, Debug)]
pub enum DecError {
  /// One of the bytes is not a number.
  ByteNaN,
  /// Passed set of bytes is empty.
  EmptyBytes,
  /// Instances with fractions can not be converted to integers.
  HasFractions,
  /// The underlying bytes represent a number greater than its associated type capacity.
  Overflow,
  /// Unsigned number can not have initial negative signs
  UnexpectedSign,
  /// Passed set of bytes has a length greater than the maximum available number of digits.
  VeryLargeBytesLen,
}
