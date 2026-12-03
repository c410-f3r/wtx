use crate::{
  collections::{ArrayVectorU8, ArrayVectorU16},
  crypto::{Agreement, CryptoError, Kem},
  misc::{Lease, SensitiveBytes, TryArithmetic as _},
  rng::CryptoRng,
};
use alloc::boxed::Box;
use core::fmt::{Debug, Formatter};

const MAX_PUBLIC_KEY_LEN: usize = 1665;
const MAX_SHARED_SECRET_LEN: usize = 80;

/// Combines a traditional Diffie-Hellman exchange with an ML-KEM encapsulation.
#[derive(Debug)]
pub struct Hybrid<A, K, const MLKEM_FIRST: bool, const ECDH_LEN: usize>
where
  K: Kem,
{
  ecdh: A,
  // Client hello has a list of agreements that would bloat the stack without boxing.
  //
  // It is a pity because CHs are usually immediately serialized into another buffer.
  ml_kem: Box<K>,
}

impl<A, K, const MLKEM_FIRST: bool, const ECDH_LEN: usize> Hybrid<A, K, MLKEM_FIRST, ECDH_LEN>
where
  A: Agreement,
  K: Kem,
{
  #[inline]
  fn split_share(share: &[u8], ml_kem_len: usize) -> crate::Result<(&[u8], &[u8])> {
    if share.len() != ml_kem_len.try_add(ECDH_LEN)? {
      return Err(CryptoError::InvalidHybridShareLength.into());
    }
    let (first, second) = share.split_at(if MLKEM_FIRST { ml_kem_len } else { ECDH_LEN });
    Ok(if MLKEM_FIRST { (first, second) } else { (second, first) })
  }
}

impl<A, K, const MLKEM_FIRST: bool, const ECDH_LEN: usize> Agreement
  for Hybrid<A, K, MLKEM_FIRST, ECDH_LEN>
where
  A: Agreement,
  K: Kem,
{
  type PublicKey = HybridPk;
  type SharedSecret = HybridSs;

  #[inline]
  fn generate<RNG>(rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self { ecdh: A::generate(rng)?, ml_kem: K::generate(rng)?.into() })
  }

  #[inline]
  fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<Self::SharedSecret> {
    let (ml_kem_ct, ecdh_pk) = Self::split_share(other_participant_pk, K::CIPHERTEXT_LEN)?;
    let ml_kem_ss = (*self.ml_kem).decapsulate(ml_kem_ct)?;
    let ecdh_ss = self.ecdh.diffie_hellman(ecdh_pk)?;
    let (first, second) = if MLKEM_FIRST {
      (ml_kem_ss.as_ref(), ecdh_ss.as_ref())
    } else {
      (ecdh_ss.as_ref(), ml_kem_ss.as_ref())
    };
    HybridSs::from_parts(first, second)
  }

  #[inline]
  fn public_key(&self) -> crate::Result<Self::PublicKey> {
    let ecdh_pk = self.ecdh.public_key()?;
    let ml_kem_pk = self.ml_kem.encapsulation_key()?;
    let (first, second) = if MLKEM_FIRST {
      (ml_kem_pk.as_ref(), ecdh_pk.as_ref())
    } else {
      (ecdh_pk.as_ref(), ml_kem_pk.as_ref())
    };
    HybridPk::from_parts(first, second)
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
    let (ml_kem_ek, ecdh_pk) = Self::split_share(client_pk, K::ENCAPSULATION_KEY_LEN)?;
    let ecdh_pub = self.ecdh.public_key()?;
    let ecdh_ss = self.ecdh.diffie_hellman(ecdh_pk)?;
    let (ml_kem_ct, ml_kem_ss) = K::encapsulate(ml_kem_ek, rng)?;
    let (ss_first, ss_second) = if MLKEM_FIRST {
      (ml_kem_ss.as_ref(), ecdh_ss.as_ref())
    } else {
      (ecdh_ss.as_ref(), ml_kem_ss.as_ref())
    };
    let (pk_first, pk_second) = if MLKEM_FIRST {
      (ml_kem_ct.as_ref(), ecdh_pub.as_ref())
    } else {
      (ecdh_pub.as_ref(), ml_kem_ct.as_ref())
    };
    Ok((HybridPk::from_parts(pk_first, pk_second)?, HybridSs::from_parts(ss_first, ss_second)?))
  }
}

/// Public key of a hybrid key exchange.
#[derive(Clone, Debug)]
pub struct HybridPk(ArrayVectorU16<u8, MAX_PUBLIC_KEY_LEN>);

impl HybridPk {
  #[inline]
  fn from_parts(first: &[u8], second: &[u8]) -> crate::Result<Self> {
    let mut bytes = ArrayVectorU16::new();
    let _ = bytes.extend_from_copyable_slices([first, second])?;
    Ok(Self(bytes))
  }
}

impl AsRef<[u8]> for HybridPk {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    &self.0
  }
}

impl Lease<[u8]> for HybridPk {
  #[inline]
  fn lease(&self) -> &[u8] {
    &self.0
  }
}

/// Shared secret of a hybrid key exchange.
#[derive(Clone)]
pub struct HybridSs(ArrayVectorU8<u8, MAX_SHARED_SECRET_LEN>);

impl HybridSs {
  #[inline]
  fn from_parts(first: &[u8], second: &[u8]) -> crate::Result<Self> {
    let mut bytes = ArrayVectorU8::new();
    let _ = bytes.extend_from_copyable_slices([first, second])?;
    Ok(Self(bytes))
  }
}

impl AsRef<[u8]> for HybridSs {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    &self.0
  }
}

impl Debug for HybridSs {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str("HybridSs")
  }
}

impl Drop for HybridSs {
  #[inline]
  fn drop(&mut self) {
    drop(SensitiveBytes::new(self.0.as_mut()));
  }
}

impl Lease<[u8]> for HybridSs {
  #[inline]
  fn lease(&self) -> &[u8] {
    &self.0
  }
}
