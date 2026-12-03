use crate::{crypto::kem::Kem, rng::CryptoRng};

type MlKem768Ty = cfg_select! {
  feature = "crypto-alr" => crate::crypto::MlKem768Alr,
  feature = "crypto-graviola" => crate::crypto::MlKem768Graviola,
  feature = "crypto-ruco" => crate::crypto::MlKem768Ruco,
  _ => crate::crypto::kem::KemDummy::<1088, 1184>,
};

/// A structure that delegates execution to the selected crypto backend.
#[derive(Debug)]
pub struct MlKem768Global(MlKem768Ty);

impl Kem for MlKem768Global {
  const CIPHERTEXT_LEN: usize = <MlKem768Ty as Kem>::CIPHERTEXT_LEN;
  const ENCAPSULATION_KEY_LEN: usize = <MlKem768Ty as Kem>::ENCAPSULATION_KEY_LEN;

  type Ciphertext = <MlKem768Ty as Kem>::Ciphertext;
  type EncapsulationKey = <MlKem768Ty as Kem>::EncapsulationKey;

  #[inline]
  fn encapsulate<RNG>(
    encapsulation_key: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::Ciphertext, [u8; 32])>
  where
    RNG: CryptoRng,
  {
    MlKem768Ty::encapsulate(encapsulation_key, rng)
  }

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(MlKem768Ty::generate(rng)?))
  }

  #[inline]
  fn decapsulate(self, ciphertext: &[u8]) -> crate::Result<[u8; 32]> {
    self.0.decapsulate(ciphertext)
  }

  #[inline]
  fn encapsulation_key(&self) -> crate::Result<Self::EncapsulationKey> {
    self.0.encapsulation_key()
  }
}
