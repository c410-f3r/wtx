use crate::{
  codec::{Decode, Encode},
  tls::{
    TlsError,
    tls_cc::TlsCc,
    tls_cc_wrappers::{TlsDecodeWrapper, TlsEncodeWrapper},
  },
  x509::{KeyTy, SignatureTy},
};

/// Signature Scheme
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SignatureScheme {
  /// `RsaPkcs1Sha256`
  RsaPkcs1Sha256 = 0x0401,
  /// `RsaPkcs1Sha384`
  RsaPkcs1Sha384 = 0x0501,
  /// `EcdsaSecp256r1Sha256`
  EcdsaSecp256r1Sha256 = 0x0403,
  /// `EcdsaSecp384r1Sha384`
  #[default]
  EcdsaSecp384r1Sha384 = 0x0503,
  /// `EcdsaSecp521r1Sha512`
  EcdsaSecp521r1Sha512 = 0x0603,
  /// `RsaPssRsaeSha256`
  RsaPssRsaeSha256 = 0x0804,
  /// `RsaPssRsaeSha384`
  RsaPssRsaeSha384 = 0x0805,
  /// `Ed25519`
  Ed25519 = 0x0807,
  /// `RsaPssPssSha256`
  RsaPssPssSha256 = 0x0809,
  /// `RsaPssPssSha384`
  RsaPssPssSha384 = 0x080a,
  /// `ML-DSA-44`
  MlDsa44 = 0x0904,
  /// `ML-DSA-65`
  MlDsa65 = 0x0905,
  /// `ML-DSA-87`
  MlDsa87 = 0x0906,
}

impl SignatureScheme {
  pub(crate) const PRIORITY: [Self; SignatureScheme::len()] = [
    Self::EcdsaSecp256r1Sha256,
    Self::MlDsa44,
    Self::EcdsaSecp384r1Sha384,
    Self::EcdsaSecp521r1Sha512,
    Self::RsaPssPssSha384,
    Self::RsaPssRsaeSha384,
    Self::RsaPkcs1Sha384,
    Self::MlDsa65,
    Self::MlDsa87,
    // NSA is deprecating 256bit ECC and 2048bit RSA. `P256` is currently in first because of
    // compatibility.
    Self::Ed25519,
    Self::RsaPkcs1Sha256,
    Self::RsaPssPssSha256,
    Self::RsaPssRsaeSha256,
  ];

  /// Used to verify existing certificates. For example, if a client wants to negotiate only with
  /// [`Self::RsaPssRsaeSha256`] but a server only serves [`SignatureTy::RsaPssSha256`], that would
  /// be a mismatch.
  #[inline]
  pub(crate) const fn cert_kt(self) -> KeyTy {
    match self {
      Self::EcdsaSecp256r1Sha256 => KeyTy::EcdsaP256,
      Self::EcdsaSecp384r1Sha384 => KeyTy::EcdsaP384,
      Self::EcdsaSecp521r1Sha512 => KeyTy::EcdsaP521,
      Self::Ed25519 => KeyTy::Ed25519,
      Self::MlDsa44 => KeyTy::MlDsa44,
      Self::MlDsa65 => KeyTy::MlDsa65,
      Self::MlDsa87 => KeyTy::MlDsa87,
      Self::RsaPssPssSha256 => KeyTy::RsaPssSha256,
      Self::RsaPssPssSha384 => KeyTy::RsaPssSha384,
      Self::RsaPkcs1Sha256
      | Self::RsaPkcs1Sha384
      | Self::RsaPssRsaeSha256
      | Self::RsaPssRsaeSha384 => KeyTy::RsaPkcs1,
    }
  }

  /// Used in TLS records like `CertificateVerify`.
  #[inline]
  pub(crate) const fn handshake_st(self) -> SignatureTy {
    match self {
      Self::RsaPkcs1Sha256 => SignatureTy::RsaPkcs1Sha256,
      Self::RsaPkcs1Sha384 => SignatureTy::RsaPkcs1Sha384,
      Self::EcdsaSecp256r1Sha256 => SignatureTy::EcdsaP256,
      Self::EcdsaSecp384r1Sha384 => SignatureTy::EcdsaP384,
      Self::EcdsaSecp521r1Sha512 => SignatureTy::EcdsaP521,
      Self::Ed25519 => SignatureTy::Ed25519,
      Self::MlDsa44 => SignatureTy::MlDsa44,
      Self::MlDsa65 => SignatureTy::MlDsa65,
      Self::MlDsa87 => SignatureTy::MlDsa87,
      Self::RsaPssRsaeSha256 | Self::RsaPssPssSha256 => SignatureTy::RsaPssSha256,
      Self::RsaPssRsaeSha384 | Self::RsaPssPssSha384 => SignatureTy::RsaPssSha384,
    }
  }

  /// Is this variant a legacy PKCS1?
  #[inline]
  pub(crate) const fn is_rsa_pkcs1(self) -> bool {
    matches!(self, Self::RsaPkcs1Sha256 | Self::RsaPkcs1Sha384)
  }

  pub(crate) const fn len() -> usize {
    13
  }
}

impl<'de> Decode<'de, TlsCc> for SignatureScheme {
  #[inline]
  fn decode(dw: &mut TlsDecodeWrapper<'de>) -> crate::Result<Self> {
    Self::try_from(<u16 as Decode<TlsCc>>::decode(dw)?)
  }
}

impl Encode<TlsCc> for SignatureScheme {
  #[inline]
  fn encode(&self, ew: &mut TlsEncodeWrapper<'_>) -> crate::Result<()> {
    ew.buffer().extend_from_copyable_slice(&u16::from(*self).to_be_bytes())?;
    Ok(())
  }
}

impl From<SignatureScheme> for u16 {
  #[inline]
  fn from(value: SignatureScheme) -> Self {
    match value {
      SignatureScheme::RsaPkcs1Sha256 => 0x0401,
      SignatureScheme::RsaPkcs1Sha384 => 0x0501,
      SignatureScheme::EcdsaSecp256r1Sha256 => 0x0403,
      SignatureScheme::EcdsaSecp384r1Sha384 => 0x0503,
      SignatureScheme::EcdsaSecp521r1Sha512 => 0x0603,
      SignatureScheme::RsaPssRsaeSha256 => 0x0804,
      SignatureScheme::RsaPssRsaeSha384 => 0x0805,
      SignatureScheme::Ed25519 => 0x0807,
      SignatureScheme::RsaPssPssSha256 => 0x0809,
      SignatureScheme::RsaPssPssSha384 => 0x080a,
      SignatureScheme::MlDsa44 => 0x0904,
      SignatureScheme::MlDsa65 => 0x0905,
      SignatureScheme::MlDsa87 => 0x0906,
    }
  }
}

impl TryFrom<u16> for SignatureScheme {
  type Error = crate::Error;

  #[inline]
  fn try_from(value: u16) -> crate::Result<Self> {
    Ok(match value {
      0x0401 => SignatureScheme::RsaPkcs1Sha256,
      0x0501 => SignatureScheme::RsaPkcs1Sha384,
      0x0403 => SignatureScheme::EcdsaSecp256r1Sha256,
      0x0503 => SignatureScheme::EcdsaSecp384r1Sha384,
      0x0603 => SignatureScheme::EcdsaSecp521r1Sha512,
      0x0804 => SignatureScheme::RsaPssRsaeSha256,
      0x0805 => SignatureScheme::RsaPssRsaeSha384,
      0x0807 => SignatureScheme::Ed25519,
      0x0809 => SignatureScheme::RsaPssPssSha256,
      0x080a => SignatureScheme::RsaPssPssSha384,
      0x0904 => SignatureScheme::MlDsa44,
      0x0905 => SignatureScheme::MlDsa65,
      0x0906 => SignatureScheme::MlDsa87,
      _ => return Err(TlsError::UnknownSignatureScheme.into()),
    })
  }
}
