use crate::{
  crypto::{Agreement, Hybrid, MlKem768Global},
  rng::CryptoRng,
};

type EcdhP256Ty = cfg_select! {
  feature = "crypto-graviola" => crate::crypto::EcdhP256Graviola,
  feature = "crypto-alr" => crate::crypto::EcdhP256Alr,
  feature = "crypto-ruco" => crate::crypto::EcdhP256Ruco,
  _ => crate::crypto::AgreementDummy::<[u8; 65], [u8; 32]>,
};
type EcdhP256MlKem768Ty = Hybrid<EcdhP256Global, MlKem768Global, false, 65>;
type EcdhP384Ty = cfg_select! {
  feature = "crypto-graviola" => crate::crypto::EcdhP384Graviola,
  feature = "crypto-alr" => crate::crypto::EcdhP384Alr,
  feature = "crypto-ruco" => crate::crypto::EcdhP384Ruco,
  _ => crate::crypto::AgreementDummy::<[u8; 97], [u8; 48]>,
};
type EcdhP521Ty = cfg_select! {
  feature = "crypto-alr" => crate::crypto::EcdhP521Alr,
  feature = "crypto-ruco" => crate::crypto::EcdhP521Ruco,
  _ => crate::crypto::AgreementDummy::<[u8; 133], [u8; 66]>,
};
type X25519Ty = cfg_select! {
  feature = "crypto-graviola" => crate::crypto::X25519Graviola,
  feature = "crypto-alr" => crate::crypto::X25519Alr,
  feature = "crypto-ruco" => crate::crypto::X25519Ruco,
  _ => crate::crypto::AgreementDummy::<[u8; 32], [u8; 32]>,
};
type X25519MlKem768Ty = Hybrid<X25519Global, MlKem768Global, true, 32>;

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct EcdhP256Global(EcdhP256Ty);

impl Agreement for EcdhP256Global {
  type PublicKey = <EcdhP256Ty as Agreement>::PublicKey;
  type SharedSecret = <EcdhP256Ty as Agreement>::SharedSecret;

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EcdhP256Ty::generate(rng)?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    self.0.diffie_hellman(other_participant_pk)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    self.0.public_key()
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    self.0.server_exchange(client_pk, rng)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct P256MlKem768Global(EcdhP256MlKem768Ty);

impl Agreement for P256MlKem768Global {
  type PublicKey = <EcdhP256MlKem768Ty as Agreement>::PublicKey;
  type SharedSecret = <EcdhP256MlKem768Ty as Agreement>::SharedSecret;

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EcdhP256MlKem768Ty::generate(rng)?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    self.0.diffie_hellman(other_participant_pk)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    self.0.public_key()
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    self.0.server_exchange(client_pk, rng)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct EcdhP384Global(EcdhP384Ty);

impl Agreement for EcdhP384Global {
  type PublicKey = <EcdhP384Ty as Agreement>::PublicKey;
  type SharedSecret = <EcdhP384Ty as Agreement>::SharedSecret;

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EcdhP384Ty::generate(rng)?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    self.0.diffie_hellman(other_participant_pk)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    self.0.public_key()
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    self.0.server_exchange(client_pk, rng)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct EcdhP521Global(EcdhP521Ty);

impl Agreement for EcdhP521Global {
  type PublicKey = <EcdhP521Ty as Agreement>::PublicKey;
  type SharedSecret = <EcdhP521Ty as Agreement>::SharedSecret;

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EcdhP521Ty::generate(rng)?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    self.0.diffie_hellman(other_participant_pk)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    self.0.public_key()
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    self.0.server_exchange(client_pk, rng)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct X25519Global(X25519Ty);

impl Agreement for X25519Global {
  type PublicKey = <X25519Ty as Agreement>::PublicKey;
  type SharedSecret = <X25519Ty as Agreement>::SharedSecret;

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(X25519Ty::generate(rng)?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    self.0.diffie_hellman(other_participant_pk)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    self.0.public_key()
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    self.0.server_exchange(client_pk, rng)
  }
}

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct X25519MlKem768Global(X25519MlKem768Ty);

impl Agreement for X25519MlKem768Global {
  type PublicKey = <X25519MlKem768Ty as Agreement>::PublicKey;
  type SharedSecret = <X25519MlKem768Ty as Agreement>::SharedSecret;

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(X25519MlKem768Ty::generate(rng)?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    self.0.diffie_hellman(other_participant_pk)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    self.0.public_key()
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    self.0.server_exchange(client_pk, rng)
  }
}
