use crate::{
  crypto::{
    Agreement, CryptoError, EcdhP256Alr, EcdhP384Alr, EcdhP521Alr, X25519Alr,
    agreement::traditional_server_exchange,
  },
  rng::CryptoRng,
};
use aws_lc_rs::{
  agreement::{
    ECDH_P256, ECDH_P384, ECDH_P521, EphemeralPrivateKey, PublicKey, UnparsedPublicKey, X25519,
    agree_ephemeral,
  },
  rand::SystemRandom,
};

impl Agreement for EcdhP256Alr {
  type PublicKey = PublicKey;
  type SharedSecret = [u8; 32];

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(
      EphemeralPrivateKey::generate(&ECDH_P256, &SystemRandom::new())
        .map_err(|_err| CryptoError::PublicKeyAgreementError)?,
    ))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    if other_participant_pk.len() != 65 {
      return Err(CryptoError::DiffieHellmanError.into());
    }
    let mut secret = [0u8; _];
    agree_ephemeral(
      self.0,
      UnparsedPublicKey::new(&ECDH_P256, other_participant_pk),
      CryptoError::DiffieHellmanError.into(),
      |value| {
        secret.copy_from_slice(value);
        crate::Result::Ok(())
      },
    )?;
    Ok(secret)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    Ok(self.0.compute_public_key().map_err(|_err| CryptoError::PublicKeyAgreementError)?)
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    _: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    traditional_server_exchange(self, client_pk)
  }
}

impl Agreement for EcdhP384Alr {
  type PublicKey = PublicKey;
  type SharedSecret = [u8; 48];

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(
      EphemeralPrivateKey::generate(&ECDH_P384, &SystemRandom::new())
        .map_err(|_err| CryptoError::PublicKeyAgreementError)?,
    ))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    if other_participant_pk.len() != 97 {
      return Err(CryptoError::DiffieHellmanError.into());
    }
    let mut secret = [0u8; _];
    agree_ephemeral(
      self.0,
      UnparsedPublicKey::new(&ECDH_P384, other_participant_pk),
      CryptoError::DiffieHellmanError.into(),
      |value| {
        secret.copy_from_slice(value);
        crate::Result::Ok(())
      },
    )?;
    Ok(secret)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    Ok(self.0.compute_public_key().map_err(|_err| CryptoError::PublicKeyAgreementError)?)
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    _: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    traditional_server_exchange(self, client_pk)
  }
}

impl Agreement for EcdhP521Alr {
  type PublicKey = PublicKey;
  type SharedSecret = [u8; 66];

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(
      EphemeralPrivateKey::generate(&ECDH_P521, &SystemRandom::new())
        .map_err(|_err| CryptoError::PublicKeyAgreementError)?,
    ))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    if other_participant_pk.len() != 133 {
      return Err(CryptoError::DiffieHellmanError.into());
    }
    let mut secret = [0u8; _];
    agree_ephemeral(
      self.0,
      UnparsedPublicKey::new(&ECDH_P521, other_participant_pk),
      CryptoError::DiffieHellmanError.into(),
      |value| {
        secret.copy_from_slice(value);
        crate::Result::Ok(())
      },
    )?;
    Ok(secret)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    Ok(self.0.compute_public_key().map_err(|_err| CryptoError::PublicKeyAgreementError)?)
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    _: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    traditional_server_exchange(self, client_pk)
  }
}

impl Agreement for X25519Alr {
  type PublicKey = PublicKey;
  type SharedSecret = [u8; 32];

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(
      EphemeralPrivateKey::generate(&X25519, &SystemRandom::new())
        .map_err(|_err| CryptoError::PublicKeyAgreementError)?,
    ))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    let mut secret = [0u8; _];
    agree_ephemeral(
      self.0,
      UnparsedPublicKey::new(&X25519, other_participant_pk),
      CryptoError::DiffieHellmanError.into(),
      |value| {
        secret.copy_from_slice(value);
        crate::Result::Ok(())
      },
    )?;
    Ok(secret)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    Ok(self.0.compute_public_key().map_err(|_err| CryptoError::PublicKeyAgreementError)?)
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    _: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    traditional_server_exchange(self, client_pk)
  }
}
