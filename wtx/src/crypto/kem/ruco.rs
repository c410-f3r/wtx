use crate::{
  crypto::{MlKem768Ruco, kem::Kem},
  rng::CryptoRng,
};
use ml_kem::{B32, Decapsulate as _, DecapsulationKey, Key, KeyExport, MlKem768, ml_kem_768};

impl Kem for MlKem768Ruco {
  const CIPHERTEXT_LEN: usize = 1088;
  const ENCAPSULATION_KEY_LEN: usize = 1184;

  type Ciphertext = ml_kem_768::Ciphertext;
  type EncapsulationKey = Key<ml_kem_768::EncapsulationKey>;

  #[inline]
  fn encapsulate<RNG>(
    encapsulation_key: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::Ciphertext, [u8; 32])>
  where
    RNG: CryptoRng,
  {
    let key_instance = Key::<ml_kem_768::EncapsulationKey>::try_from(encapsulation_key)?;
    let key = <ml_kem_768::EncapsulationKey>::new(&key_instance)?;
    let mut randomness = [0u8; 32];
    rng.fill_slice(&mut randomness);
    let (ciphertext, shared_secret) = key.encapsulate_deterministic(&B32::from(randomness));
    Ok((ciphertext, shared_secret.into()))
  }

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    let mut seed = [0u8; 64];
    rng.fill_slice(&mut seed);
    Ok(Self(<DecapsulationKey<MlKem768>>::from_seed(seed.into())))
  }

  #[inline]
  fn decapsulate(self, ciphertext: &[u8]) -> crate::Result<[u8; 32]> {
    let ciphertext_instance = <ml_kem_768::Ciphertext>::try_from(ciphertext)?;
    let shared_secret = self.0.decapsulate(&ciphertext_instance);
    let mut rslt = [0u8; 32];
    rslt.copy_from_slice(shared_secret.as_ref());
    Ok(rslt)
  }

  #[inline]
  fn encapsulation_key(&self) -> crate::Result<Self::EncapsulationKey> {
    let encapsulation_key: &ml_kem_768::EncapsulationKey = self.0.encapsulation_key();
    Ok(<ml_kem_768::EncapsulationKey as KeyExport>::to_bytes(encapsulation_key))
  }
}
