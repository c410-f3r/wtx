#[cfg(feature = "crypto-alr")]
mod alr;
pub(crate) mod global;
#[cfg(feature = "crypto-graviola")]
mod graviola;
#[cfg(feature = "crypto-ruco")]
mod ruco;

use crate::{crypto::dummy_crypto_call, rng::CryptoRng};

/// Key Encapsulation Mechanism.
pub trait Kem: Sized {
  /// Ciphertext length
  const CIPHERTEXT_LEN: usize;
  /// Encapsulation key length
  const ENCAPSULATION_KEY_LEN: usize;

  /// Ciphertext
  type Ciphertext: AsRef<[u8]>;
  /// Encapsulation key
  type EncapsulationKey: AsRef<[u8]>;

  /// Encapsulates a shared secret to the serialized `encapsulation_key`.
  fn encapsulate<RNG>(
    encapsulation_key: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::Ciphertext, [u8; 32])>
  where
    RNG: CryptoRng;

  /// Creates a new random instance.
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng;

  /// Decapsulates `ciphertext` and returns the shared secret.
  fn decapsulate(self, ciphertext: &[u8]) -> crate::Result<[u8; 32]>;

  /// Returns the serialized encapsulation key associated to `self`.
  fn encapsulation_key(&self) -> crate::Result<Self::EncapsulationKey>;
}

/// Dummy [`Kem`] implementation used when no backend is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KemDummy<const CIPHERTEXT_LEN: usize, const ENCAPSULATION_KEY_LEN: usize>;

impl<const CIPHERTEXT_LEN: usize, const ENCAPSULATION_KEY_LEN: usize> Kem
  for KemDummy<CIPHERTEXT_LEN, ENCAPSULATION_KEY_LEN>
{
  const CIPHERTEXT_LEN: usize = CIPHERTEXT_LEN;
  const ENCAPSULATION_KEY_LEN: usize = ENCAPSULATION_KEY_LEN;

  type Ciphertext = [u8; CIPHERTEXT_LEN];
  type EncapsulationKey = [u8; ENCAPSULATION_KEY_LEN];

  #[inline]
  fn encapsulate<RNG>(_: &[u8], _: &mut RNG) -> crate::Result<(Self::Ciphertext, [u8; 32])>
  where
    RNG: CryptoRng,
  {
    dummy_crypto_call();
  }

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    dummy_crypto_call();
  }

  #[inline]
  fn decapsulate(self, _: &[u8]) -> crate::Result<[u8; 32]> {
    dummy_crypto_call();
  }

  #[inline]
  fn encapsulation_key(&self) -> crate::Result<Self::EncapsulationKey> {
    dummy_crypto_call();
  }
}
