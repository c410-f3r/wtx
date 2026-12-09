/// Crypto error
#[derive(Clone, Copy, Debug)]
pub enum CryptoError {
  /// Diffie Hellman Error
  DiffieHellmanError,
  /// ECDSA signature error
  EcdsaSignatureError,
  /// Ed25519 signature error
  Ed25519SignatureError,
  /// Ephemeral Secret Key Error
  EphemeralSecretKeyError,
  /// Opaque error originated from `Hkdf::expand`
  HkdfExpandError,
  /// Opaque error originated from `Hkdf::from_prk`
  HkdfFromPrkError,
  /// A tag does not match the computed value
  HmacVerificationError,
  /// Opaque error originated from AES operations
  InvalidAesData,
  /// Opaque error originated from AES-128 operations
  InvalidAes128GcmData,
  /// Opaque error originated from AES-256 operations
  InvalidAes256GcmData,
  /// Opaque error originated from `Chacha20Poly1305` operations
  InvalidChacha20Poly1305Data,
  /// Invalid Hash Length
  InvalidHashLength,
  /// Invalid hybrid share length
  InvalidHybridShareLength,
  /// Large HKDF Output
  LargeHkdfOutput,
  /// ML-DSA signing error
  MlDsaSigningError,
  /// ML-DSA verification error
  MlDsaVerificationError,
  /// ML-KEM decapsulation error
  MlKemDecapsulateError,
  /// ML-KEM encapsulation error
  MlKemEncapsulateError,
  /// ML-KEM generation error
  MlKemGenerationError,
  /// Public Key Agreement Error
  PublicKeyAgreementError,
  /// RSA signature error
  RsaSignatureError,
  /// Sig Key Error
  SigningKeyError,
  /// Unsupported Signature Oid
  UnsupportedKeyOid,
  /// Unsupported Signature Oid
  UnsupportedSignatureOid,
  /// Unknown Signature Type
  UnknownSignatureTy,
}
