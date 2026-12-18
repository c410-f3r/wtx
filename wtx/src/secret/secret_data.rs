use crate::rng::CryptoRng;
use core::ops::Deref;

/// Secret data
pub trait SecretData: Sized {
  /// Representation source
  type ReprSrc<'this>: Deref;

  /// A [`SecretData::from_mut_with_rng`] version that uses a built-in RNG.
  #[inline]
  fn from_mut(data: &mut <Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    #[cfg(feature = "std")]
    {
      use crate::rng::CryptoSeedableRng as _;
      Self::from_mut_with_rng(data, &mut crate::rng::ChaCha20::from_std_random()?)
    }
    #[cfg(not(feature = "std"))]
    {
      let _ = data;
      Err(crate::Error::UnsupportedOperation)
    }
  }

  /// New instance where `data` will be zeroed regardless if an error occurred.
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng;

  /// A [`SecretData::from_ref_with_rng`] version that uses a built-in RNG.
  #[inline]
  fn from_ref(data: &<Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    #[cfg(feature = "std")]
    {
      use crate::rng::CryptoSeedableRng as _;
      Self::from_ref_with_rng(data, &mut crate::rng::ChaCha20::from_std_random()?)
    }
    #[cfg(not(feature = "std"))]
    {
      let _ = data;
      Err(crate::Error::UnsupportedOperation)
    }
  }

  /// New instance where `data` is not zeroed. However, the source of `data` must be zeroed
  /// afterwards.
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng;

  /// Representation source
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>>;
}
