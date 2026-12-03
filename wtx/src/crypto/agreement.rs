#[cfg(feature = "crypto-alr")]
mod alr;
pub(crate) mod global;
#[cfg(feature = "crypto-graviola")]
mod graviola;
pub(crate) mod hybrid;
#[cfg(feature = "crypto-ruco")]
mod ruco;

use crate::{crypto::dummy_crypto_call, misc::DefaultArray, rng::CryptoRng};
use core::marker::PhantomData;

/// Temporary single-use secret key.
pub trait Agreement: Sized {
  /// Public key
  type PublicKey: AsRef<[u8]>;
  /// Shared secret
  type SharedSecret: AsRef<[u8]>;

  /// Generates a symmetric cryptographic key.
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret>;

  /// New random ephemeral secret key
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng;

  /// Associated public key of an ephemeral secret
  fn public_key(&self) -> crate::Result<Self::PublicKey>;

  /// Server-side exchange that produces the key share that must be sent to the client and
  /// the shared secret.
  fn server_exchange<RNG>(
    self,
    client_pk: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng;
}

/// Dummy [`Agreement`] implementation used when no backend is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AgreementDummy<PK, SS>(PhantomData<(PK, SS)>);

impl<PK, SS> Agreement for AgreementDummy<PK, SS>
where
  PK: AsRef<[u8]> + DefaultArray,
  SS: AsRef<[u8]> + DefaultArray,
{
  type PublicKey = PK;
  type SharedSecret = SS;

  #[inline]
  fn generate<RNG>(_: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(PhantomData))
  }

  #[inline]
  fn diffie_hellman(self, _: &[u8]) -> crate::Result<Self::SharedSecret> {
    dummy_crypto_call();
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    dummy_crypto_call();
  }

  #[inline]
  fn server_exchange<RNG>(
    self,
    _: &[u8],
    _: &mut RNG,
  ) -> crate::Result<(Self::PublicKey, Self::SharedSecret)>
  where
    RNG: CryptoRng,
  {
    dummy_crypto_call();
  }
}

#[cfg(any(feature = "crypto-alr", feature = "crypto-graviola", feature = "crypto-ruco"))]
#[inline]
fn traditional_server_exchange<A>(
  agreement: A,
  client_pk: &[u8],
) -> crate::Result<(A::PublicKey, A::SharedSecret)>
where
  A: Agreement,
{
  let pk = agreement.public_key()?;
  let ss = agreement.diffie_hellman(client_pk)?;
  Ok((pk, ss))
}
