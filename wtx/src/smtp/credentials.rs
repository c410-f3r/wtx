/// Credentials
#[derive(Debug)]
pub enum Credentials<SECRET, STRING> {
  /// Authentication is performed through the sending of the associated fields in plain data.
  /// However, the connection can be encrypted.
  Plain {
    /// Username
    username: STRING,
    /// Password
    password: SECRET,
  },
}
