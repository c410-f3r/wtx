use crate::{
  crypto::{
    Agreement, AsRefWrapper, CryptoError, EcdhP256Graviola, EcdhP384Graviola, X25519Graviola,
    agreement::traditional_server_exchange,
  },
  rng::CryptoRng,
};
use graviola::key_agreement::{p256, p384, x25519};

impl Agreement for EcdhP256Graviola {
  type PublicKey = [u8; 65];
  type SharedSecret = AsRefWrapper<p256::SharedSecret>;

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(p256::PrivateKey::new_random()?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    let pk_bytes: &[u8; 65] =
      other_participant_pk.try_into().map_err(|_err| CryptoError::PublicKeyAgreementError)?;
    let pk = p256::PublicKey::from_x962_uncompressed(pk_bytes)
      .map_err(|_err| CryptoError::PublicKeyAgreementError)?;
    let shared = self.0.diffie_hellman(&pk).map_err(|_err| CryptoError::PublicKeyAgreementError)?;
    Ok(AsRefWrapper(shared))
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    Ok(self.0.public_key_uncompressed())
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

impl Agreement for EcdhP384Graviola {
  type PublicKey = [u8; 97];
  type SharedSecret = AsRefWrapper<p384::SharedSecret>;

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(p384::PrivateKey::new_random()?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    let pk_bytes: &[u8; 97] =
      other_participant_pk.try_into().map_err(|_err| CryptoError::PublicKeyAgreementError)?;
    let pk = p384::PublicKey::from_x962_uncompressed(pk_bytes)
      .map_err(|_err| CryptoError::PublicKeyAgreementError)?;
    let shared = self.0.diffie_hellman(&pk).map_err(|_err| CryptoError::PublicKeyAgreementError)?;
    Ok(AsRefWrapper(shared))
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    Ok(self.0.public_key_uncompressed())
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

impl Agreement for X25519Graviola {
  type PublicKey = [u8; 32];
  type SharedSecret = AsRefWrapper<x25519::SharedSecret>;

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(x25519::PrivateKey::new_random()?))
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    let pk_bytes: &[u8; 32] =
      other_participant_pk.try_into().map_err(|_err| CryptoError::PublicKeyAgreementError)?;
    let pk = x25519::PublicKey::from_array(pk_bytes);
    let shared = self.0.diffie_hellman(&pk).map_err(|_err| CryptoError::PublicKeyAgreementError)?;
    Ok(AsRefWrapper(shared))
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    Ok(self.0.public_key().as_bytes())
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

impl AsRef<[u8]> for AsRefWrapper<p256::SharedSecret> {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    &self.0.0
  }
}

impl AsRef<[u8]> for AsRefWrapper<p384::SharedSecret> {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    &self.0.0
  }
}

impl AsRef<[u8]> for AsRefWrapper<x25519::SharedSecret> {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    &self.0.0
  }
}
