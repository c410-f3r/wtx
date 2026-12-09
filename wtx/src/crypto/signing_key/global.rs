use crate::{
  crypto::{HashTy, SigningKey, SigningOutput},
  rng::CryptoRng,
};

type EcdsaP256SigningKeyTy = cfg_select! {
  feature = "crypto-graviola" => crate::crypto::EcdsaP256SigningKeyGraviola,
  feature = "crypto-alr" => crate::crypto::EcdsaP256SigningKeyAlr,
  feature = "crypto-ruco" => crate::crypto::EcdsaP256SigningKeyRuco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 64]>,
};

type EcdsaP384SigningKeyTy = cfg_select! {
  feature = "crypto-graviola" => crate::crypto::EcdsaP384SigningKeyGraviola,
  feature = "crypto-alr" => crate::crypto::EcdsaP384SigningKeyAlr,
  feature = "crypto-ruco" => crate::crypto::EcdsaP384SigningKeyRuco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 96]>,
};

type EcdsaP521SigningKeyTy = cfg_select! {
  feature = "crypto-alr" => crate::crypto::EcdsaP521SigningKeyAlr,
  feature = "crypto-ruco" => crate::crypto::EcdsaP521SigningKeyRuco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 140]>,
};

type Ed25519SigningKeyTy = cfg_select! {
  feature = "crypto-graviola" => crate::crypto::Ed25519SigningKeyGraviola,
  feature = "crypto-alr" => crate::crypto::Ed25519SigningKeyAlr,
  feature = "crypto-ruco" => crate::crypto::Ed25519SigningKeyRuco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 64]>,
};

type MlDsa44SigningKeyTy = cfg_select! {
  feature = "crypto-alr" => crate::crypto::MlDsa44Alr,
  feature = "crypto-ruco" => crate::crypto::MlDsa44Ruco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 2420]>,
};

type MlDsa65SigningKeyTy = cfg_select! {
  feature = "crypto-alr" => crate::crypto::MlDsa65Alr,
  feature = "crypto-ruco" => crate::crypto::MlDsa65Ruco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 3309]>,
};

type MlDsa87SigningKeyTy = cfg_select! {
  feature = "crypto-alr" => crate::crypto::MlDsa87Alr,
  feature = "crypto-ruco" => crate::crypto::MlDsa87Ruco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 4627]>,
};

type RsaPkcs1SigningKeyTy = cfg_select! {
  feature = "crypto-graviola" => crate::crypto::RsaPkcs1SigningKeyGraviola,
  feature = "crypto-alr" => crate::crypto::RsaPkcs1SigningKeyAlr,
  feature = "crypto-ruco" => crate::crypto::RsaPkcs1SigningKeyRuco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 0]>,
};

type RsaPssSigningKeyTy = cfg_select! {
  feature = "crypto-graviola" => crate::crypto::RsaPssSigningKeyGraviola,
  feature = "crypto-alr" => crate::crypto::RsaPssSigningKeyAlr,
  feature = "crypto-ruco" => crate::crypto::RsaPssSigningKeyRuco,
  _ => crate::crypto::SigningKeyDummy::<[u8; 0]>,
};

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct EcdsaP256SigningKeyGlobal(EcdsaP256SigningKeyTy);

impl SigningKey for EcdsaP256SigningKeyGlobal {
  type Signature = <EcdsaP256SigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(EcdsaP256SigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    EcdsaP256SigningKeyTy::validate(msg, pk, so)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct EcdsaP384SigningKeyGlobal(EcdsaP384SigningKeyTy);

impl SigningKey for EcdsaP384SigningKeyGlobal {
  type Signature = <EcdsaP384SigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(EcdsaP384SigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    EcdsaP384SigningKeyTy::validate(msg, pk, so)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct EcdsaP521SigningKeyGlobal(EcdsaP521SigningKeyTy);

impl SigningKey for EcdsaP521SigningKeyGlobal {
  type Signature = <EcdsaP521SigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(EcdsaP521SigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    EcdsaP521SigningKeyTy::validate(msg, pk, so)
  }
}

/// A structure that delegates execution to the selected crypto backend for Ed25519.
#[derive(Debug)]
pub struct Ed25519SigningKeyGlobal(Ed25519SigningKeyTy);

impl SigningKey for Ed25519SigningKeyGlobal {
  type Signature = <Ed25519SigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(Ed25519SigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    Ed25519SigningKeyTy::validate(msg, pk, so)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct MlDsa44SigningKeyGlobal(MlDsa44SigningKeyTy);

impl SigningKey for MlDsa44SigningKeyGlobal {
  type Signature = <MlDsa44SigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(MlDsa44SigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    MlDsa44SigningKeyTy::validate(msg, pk, so)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct MlDsa65SigningKeyGlobal(MlDsa65SigningKeyTy);

impl SigningKey for MlDsa65SigningKeyGlobal {
  type Signature = <MlDsa65SigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(MlDsa65SigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    MlDsa65SigningKeyTy::validate(msg, pk, so)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct MlDsa87SigningKeyGlobal(MlDsa87SigningKeyTy);

impl SigningKey for MlDsa87SigningKeyGlobal {
  type Signature = <MlDsa87SigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(MlDsa87SigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    MlDsa87SigningKeyTy::validate(msg, pk, so)
  }
}

/// A structure that delegates execution to the selected crypto backend for RSA PKCS1.
#[derive(Debug)]
pub struct RsaPkcs1SigningKeyGlobal(RsaPkcs1SigningKeyTy);

impl SigningKey for RsaPkcs1SigningKeyGlobal {
  type Signature = <RsaPkcs1SigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(RsaPkcs1SigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    RsaPkcs1SigningKeyTy::validate(msg, pk, so)
  }
}

/// A structure that delegates execution to the selected crypto backend for RSA PSS.
#[derive(Debug)]
pub struct RsaPssSigningKeyGlobal(RsaPssSigningKeyTy);

impl SigningKey for RsaPssSigningKeyGlobal {
  type Signature = <RsaPssSigningKeyTy as SigningKey>::Signature;

  #[inline]
  fn from_pkcs8(bytes: &[u8], hash_ty: HashTy) -> crate::Result<Self> {
    Ok(Self(RsaPssSigningKeyTy::from_pkcs8(bytes, hash_ty)?))
  }

  #[inline]
  fn sign<RNG>(&self, msg: &[u8], rng: &mut RNG) -> crate::Result<SigningOutput<Self::Signature>>
  where
    RNG: CryptoRng,
  {
    self.0.sign(msg, rng)
  }

  #[inline]
  fn validate(msg: &[u8], pk: &[u8], so: &SigningOutput<&[u8]>) -> crate::Result<()> {
    RsaPssSigningKeyTy::validate(msg, pk, so)
  }
}
