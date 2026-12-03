use crate::{
  crypto::{MlKem768Graviola, kem::Kem},
  rng::CryptoRng,
};
use graviola::key_agreement::mlkem768::{Ciphertext, DecapKey, EncapKey};

impl Kem for MlKem768Graviola {
  const CIPHERTEXT_LEN: usize = 1088;
  const ENCAPSULATION_KEY_LEN: usize = 1184;

  type Ciphertext = [u8; 1088];
  type EncapsulationKey = [u8; 1184];

  #[inline]
  fn encapsulate<RNG>(
    encapsulation_key: &[u8],
    _: &mut RNG,
  ) -> crate::Result<(Self::Ciphertext, [u8; 32])>
  where
    RNG: CryptoRng,
  {
    let encapsulation_key_instance: [u8; Self::ENCAPSULATION_KEY_LEN] =
      encapsulation_key.try_into()?;
    let key = EncapKey::from_bytes(&encapsulation_key_instance)?;
    let (shared_secret, ciphertext) = key.encaps()?;
    Ok((*ciphertext.as_ref(), *shared_secret.as_ref()))
  }

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(DecapKey::generate()?))
  }

  #[inline]
  fn decapsulate(self, ciphertext: &[u8]) -> crate::Result<[u8; 32]> {
    let ciphertext_instance: [u8; Self::CIPHERTEXT_LEN] = ciphertext.try_into()?;
    let shared_secret = self.0.decaps(&Ciphertext::from(ciphertext_instance));
    let mut rslt = [0u8; 32];
    rslt.copy_from_slice(shared_secret.as_ref());
    Ok(rslt)
  }

  #[inline]
  fn encapsulation_key(&self) -> crate::Result<Self::EncapsulationKey> {
    Ok(self.0.encapsulation_key().as_bytes())
  }
}
