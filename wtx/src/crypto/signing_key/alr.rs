use crate::crypto::CryptoError;
use aws_lc_rs::signature::{UnparsedPublicKey, VerificationAlgorithm};

#[inline]
fn validate_signature(
  alg: &'static dyn VerificationAlgorithm,
  err: CryptoError,
  msg: &[u8],
  pk: &[u8],
  signature: &[u8],
) -> crate::Result<()> {
  UnparsedPublicKey::new(alg, pk).verify(msg, signature).map_err(|_err| err.into())
}

mod ecdsa {
  use crate::{
    collections::ArrayVectorCopy,
    crypto::{
      CryptoError, EcdsaP256SigningKeyAlr, EcdsaP384SigningKeyAlr, EcdsaP521SigningKeyAlr,
      Ed25519SigningKeyAlr, HashTy, SigningOutput,
      signing_key::{SigningKey, alr::validate_signature},
    },
    rng::CryptoRng,
  };
  use aws_lc_rs::{
    rand::SystemRandom,
    signature::{
      ECDSA_P256_SHA256_ASN1, ECDSA_P256_SHA256_ASN1_SIGNING, ECDSA_P384_SHA384_ASN1,
      ECDSA_P384_SHA384_ASN1_SIGNING, ECDSA_P521_SHA512_ASN1, ECDSA_P521_SHA512_ASN1_SIGNING,
      ED25519, EcdsaKeyPair, Ed25519KeyPair,
    },
  };

  impl SigningKey for EcdsaP256SigningKeyAlr {
    type Signature = ArrayVectorCopy<u8, 72>;

    #[inline]
    fn from_pkcs8(bytes: &[u8], _: HashTy) -> crate::Result<Self> {
      Ok(Self(
        EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, bytes)
          .map_err(|_err| CryptoError::SigningKeyError)?,
      ))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      let local_signature =
        self.0.sign(&SystemRandom::new(), msg).map_err(|_err| CryptoError::EcdsaSignatureError)?;
      let mut signature = ArrayVectorCopy::new();
      signature.extend_from_copyable_slice(local_signature.as_ref())?;
      Ok(SigningOutput::new(HashTy::Sha256, signature))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(
        &ECDSA_P256_SHA256_ASN1,
        CryptoError::EcdsaSignatureError,
        msg,
        pk,
        so.signature(),
      )
    }
  }

  impl SigningKey for EcdsaP384SigningKeyAlr {
    type Signature = ArrayVectorCopy<u8, 104>;

    #[inline]
    fn from_pkcs8(bytes: &[u8], _: HashTy) -> crate::Result<Self> {
      Ok(Self(
        EcdsaKeyPair::from_pkcs8(&ECDSA_P384_SHA384_ASN1_SIGNING, bytes)
          .map_err(|_err| CryptoError::SigningKeyError)?,
      ))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      let local_signature =
        self.0.sign(&SystemRandom::new(), msg).map_err(|_err| CryptoError::EcdsaSignatureError)?;
      let mut signature = ArrayVectorCopy::new();
      signature.extend_from_copyable_slice(local_signature.as_ref())?;
      Ok(SigningOutput::new(HashTy::Sha384, signature))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(
        &ECDSA_P384_SHA384_ASN1,
        CryptoError::EcdsaSignatureError,
        msg,
        pk,
        so.signature(),
      )
    }
  }

  impl SigningKey for EcdsaP521SigningKeyAlr {
    type Signature = ArrayVectorCopy<u8, 140>;

    #[inline]
    fn from_pkcs8(bytes: &[u8], _: HashTy) -> crate::Result<Self> {
      Ok(Self(
        EcdsaKeyPair::from_pkcs8(&ECDSA_P521_SHA512_ASN1_SIGNING, bytes)
          .map_err(|_err| CryptoError::SigningKeyError)?,
      ))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      let local_signature =
        self.0.sign(&SystemRandom::new(), msg).map_err(|_err| CryptoError::EcdsaSignatureError)?;
      let mut signature = ArrayVectorCopy::new();
      signature.extend_from_copyable_slice(local_signature.as_ref())?;
      Ok(SigningOutput::new(HashTy::Sha512, signature))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(
        &ECDSA_P521_SHA512_ASN1,
        CryptoError::EcdsaSignatureError,
        msg,
        pk,
        so.signature(),
      )
    }
  }

  impl SigningKey for Ed25519SigningKeyAlr {
    type Signature = [u8; 64];

    #[inline]
    fn from_pkcs8(bytes: &[u8], _: HashTy) -> crate::Result<Self> {
      Ok(Self(
        Ed25519KeyPair::from_pkcs8_maybe_unchecked(bytes)
          .map_err(|_err| CryptoError::SigningKeyError)?,
      ))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      let local_signature =
        self.0.try_sign(msg).map_err(|_err| CryptoError::Ed25519SignatureError)?;
      Ok(SigningOutput::new(HashTy::Sha512, local_signature.as_ref().try_into()?))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(&ED25519, CryptoError::Ed25519SignatureError, msg, pk, so.signature())
    }
  }
}

mod dsa {
  use crate::{
    crypto::{
      CryptoError, HashTy, MlDsa44Alr, MlDsa65Alr, MlDsa87Alr, SigningOutput,
      signing_key::{SigningKey, alr::validate_signature},
    },
    rng::CryptoRng,
  };
  use alloc::boxed::Box;
  use aws_lc_rs::signature::{
    ML_DSA_44, ML_DSA_44_SIGNING, ML_DSA_65, ML_DSA_65_SIGNING, ML_DSA_87, ML_DSA_87_SIGNING,
    PqdsaKeyPair, PqdsaSigningAlgorithm,
  };

  impl SigningKey for MlDsa44Alr {
    type Signature = Box<[u8]>;

    #[inline]
    fn from_pkcs8(bytes: &[u8], _: HashTy) -> crate::Result<Self> {
      Ok(Self(from_pkcs8(bytes, &ML_DSA_44_SIGNING)?))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      Ok(SigningOutput::from_signature(sign::<2420>(&self.0, msg)?))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(&ML_DSA_44, CryptoError::MlDsaVerificationError, msg, pk, so.signature())
    }
  }

  impl SigningKey for MlDsa65Alr {
    type Signature = Box<[u8]>;

    #[inline]
    fn from_pkcs8(bytes: &[u8], _: HashTy) -> crate::Result<Self> {
      Ok(Self(from_pkcs8(bytes, &ML_DSA_65_SIGNING)?))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      Ok(SigningOutput::from_signature(sign::<3309>(&self.0, msg)?))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(&ML_DSA_65, CryptoError::MlDsaVerificationError, msg, pk, so.signature())
    }
  }

  impl SigningKey for MlDsa87Alr {
    type Signature = Box<[u8]>;

    #[inline]
    fn from_pkcs8(bytes: &[u8], _: HashTy) -> crate::Result<Self> {
      Ok(Self(from_pkcs8(bytes, &ML_DSA_87_SIGNING)?))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      Ok(SigningOutput::from_signature(sign::<4627>(&self.0, msg)?))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(&ML_DSA_87, CryptoError::MlDsaVerificationError, msg, pk, so.signature())
    }
  }

  #[inline]
  fn from_pkcs8(
    bytes: &[u8],
    signing_algorithm: &'static PqdsaSigningAlgorithm,
  ) -> crate::Result<PqdsaKeyPair> {
    PqdsaKeyPair::from_pkcs8(signing_algorithm, bytes)
      .map_err(|_err| CryptoError::SigningKeyError.into())
  }

  #[inline]
  fn sign<const N: usize>(key_pair: &PqdsaKeyPair, msg: &[u8]) -> crate::Result<Box<[u8]>> {
    let mut signature = alloc::vec![0u8; N];
    let _ = key_pair.sign(msg, &mut signature).map_err(|_err| CryptoError::MlDsaSigningError)?;
    Ok(signature.into_boxed_slice())
  }
}

mod rsa {
  use crate::{
    collections::VectorUsize,
    crypto::{
      CryptoError, HashTy, RsaPkcs1SigningKeyAlr, RsaPssSigningKeyAlr, SigningOutput,
      signing_key::{SigningKey, alr::validate_signature},
    },
    rng::CryptoRng,
  };
  use aws_lc_rs::{rand::SystemRandom, signature::RsaKeyPair};

  impl SigningKey for RsaPkcs1SigningKeyAlr {
    type Signature = VectorUsize<u8>;

    #[inline]
    fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
      Ok(Self((
        hash_ty,
        RsaKeyPair::from_pkcs8(bytes).map_err(|_err| CryptoError::SigningKeyError)?,
      )))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      let mut signature = VectorUsize::from_vec(alloc::vec![0; self.0.1.public_modulus_len()])?;
      self
        .0
        .1
        .sign(self.0.0.rsa_pkcs1_enc_alr(), &SystemRandom::new(), msg, &mut signature)
        .map_err(|_err| CryptoError::RsaSignatureError)?;
      Ok(SigningOutput::new(self.0.0, signature))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(
        so.hash_ty().rsa_pkcs1_params_alr(),
        CryptoError::RsaSignatureError,
        msg,
        pk,
        so.signature(),
      )
    }
  }

  impl SigningKey for RsaPssSigningKeyAlr {
    type Signature = VectorUsize<u8>;

    #[inline]
    fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
      Ok(Self((
        hash_ty,
        RsaKeyPair::from_pkcs8(bytes).map_err(|_err| CryptoError::SigningKeyError)?,
      )))
    }

    #[inline]
    fn sign<RNG>(&self, msg: &[u8], _: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
    where
      RNG: CryptoRng,
    {
      let mut signature = VectorUsize::from_vec(alloc::vec![0; self.0.1.public_modulus_len()])?;
      self
        .0
        .1
        .sign(self.0.0.rsa_pss_enc_alr(), &SystemRandom::new(), msg, &mut signature)
        .map_err(|_err| CryptoError::RsaSignatureError)?;
      Ok(SigningOutput::new(self.0.0, signature))
    }

    #[inline]
    fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
      validate_signature(
        so.hash_ty().rsa_pss_params_alr(),
        CryptoError::RsaSignatureError,
        msg,
        pk,
        so.signature(),
      )
    }
  }
}
