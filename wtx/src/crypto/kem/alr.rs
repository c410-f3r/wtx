use crate::{
  crypto::{AsRefWrapper, CryptoError, MlKem768Alr, kem::Kem},
  rng::CryptoRng,
};
use aws_lc_rs::kem::{
  Ciphertext, DecapsulationKey, EncapsulationKey, EncapsulationKeyBytes, ML_KEM_768,
};

impl Kem for MlKem768Alr {
  const CIPHERTEXT_LEN: usize = 1088;
  const ENCAPSULATION_KEY_LEN: usize = 1184;

  type Ciphertext = Ciphertext<'static>;
  type EncapsulationKey = AsRefWrapper<EncapsulationKeyBytes<'static>>;

  #[inline]
  fn encapsulate<RNG>(
    encapsulation_key: &[u8],
    _: &mut RNG,
  ) -> crate::Result<(Self::Ciphertext, [u8; 32])>
  where
    RNG: CryptoRng,
  {
    let key = EncapsulationKey::new(&ML_KEM_768, encapsulation_key)
      .map_err(|_err| CryptoError::MlKemEncapsulateError)?;
    let (ciphertext, shared_secret) =
      key.encapsulate().map_err(|_err| CryptoError::MlKemEncapsulateError)?;
    let mut rslt = [0u8; 32];
    rslt.copy_from_slice(shared_secret.as_ref());
    Ok((ciphertext, rslt))
  }

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(
      DecapsulationKey::generate(&ML_KEM_768).map_err(|_err| CryptoError::MlKemGenerationError)?,
    ))
  }

  #[inline]
  fn decapsulate(self, ciphertext: &[u8]) -> crate::Result<[u8; 32]> {
    let shared_secret = self
      .0
      .decapsulate(Ciphertext::from(ciphertext))
      .map_err(|_err| CryptoError::MlKemDecapsulateError)?;
    let mut rslt = [0u8; 32];
    rslt.copy_from_slice(shared_secret.as_ref());
    Ok(rslt)
  }

  #[inline]
  fn encapsulation_key(&self) -> crate::Result<Self::EncapsulationKey> {
    let encapsulation_key =
      self.0.encapsulation_key().map_err(|_err| CryptoError::MlKemEncapsulateError)?;
    Ok(AsRefWrapper(
      encapsulation_key.key_bytes().map_err(|_err| CryptoError::MlKemEncapsulateError)?,
    ))
  }
}

impl AsRef<[u8]> for AsRefWrapper<EncapsulationKeyBytes<'static>> {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    self.0.as_ref()
  }
}
