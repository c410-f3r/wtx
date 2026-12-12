/// SMTP error

#[derive(Debug)]
pub enum SmtpError {
  /// Authentication error
  AuthenticationError,
  /// Empty line
  EmptyLine,
  /// Invalid hostname evaluation
  InvalidHostnameEvaluation,
  /// A message field contains characters that are not allowed (e.g. CR/LF).
  InvalidMessageField,
  /// Invalid reply
  InvalidReply,
  /// Line does not have code
  LineDoesNotHaveCode,
  /// Line overflow
  LineOverflow,
  /// Message body is not set
  MessageBodyIsNotSet,
  /// Message sender is not set
  MessageFromIsNotSet,
  /// Message subject is not set
  MessageSubjectIsNotSet,
  /// Message is not EHLO.
  MessageIsNotEhlo,
  /// Message overflow
  MessageOverflow,
  /// Message recipient list is empty
  MessageToIsEmpty,
  /// Message recipient is not set
  MessageToIsNotSet,
  /// Mismatched code
  MismatchedCode,
  /// Mismatched especial code
  MismatchedEsc,
  /// Unexpected response code
  UnexpectedResponseCode,
}
