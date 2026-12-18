//! Secret

mod encrypted_chunk;
#[cfg(target_os = "linux")]
mod memfd_secret;
mod protected_chunk;
mod secret_data;

use crate::{collections::SingleTypeStorage, misc::Lease, rng::CryptoRng};
use alloc::string::String;
use core::ops::Deref;
pub use encrypted_chunk::{
  EncryptedChunk, EncryptedChunkArray, EncryptedChunkArrayReprSrc, EncryptedChunkFixedStr,
  EncryptedChunkFixedStrReprSrc, EncryptedChunkSlice, EncryptedChunkSliceReprSrc,
  EncryptedChunkStr, EncryptedChunkStrReprSrc,
};
#[cfg(target_os = "linux")]
pub use memfd_secret::{
  MemFdSecret, MemFdSecretArray, MemFdSecretArrayReprSrc, MemFdSecretFixedStr,
  MemFdSecretFixedStrReprSrc, MemFdSecretSlice, MemFdSecretSliceReprSrc, MemFdSecretStr,
  MemFdSecretStrReprSrc,
};
pub use protected_chunk::ProtectedChunk;
pub use secret_data::SecretData;

/// A `Secret` backed by an array.
pub type SecretArray<const N: usize> = Secret<SecretDataArray<N>>;
/// A `Secret` backed by a fixed-size string.
pub type SecretFixedStr<const N: usize> = Secret<SecretDataFixedStr<N>>;
/// A `Secret` backed by a slice.
pub type SecretSlice = Secret<SecretDataSlice>;
/// A `Secret` backed by a string slice.
pub type SecretStr = Secret<SecretDataStr>;

cfg_select! {
  target_os = "linux" => {
    type SecretDataArray<const N: usize> = MemFdSecretArray<N>;
    type SecretDataFixedStr<const N: usize> = MemFdSecretFixedStr<N>;
    type SecretDataSlice = MemFdSecretSlice;
    type SecretDataStr = MemFdSecretStr;
  }
  _ => {
    type SecretDataArray<const N: usize> = EncryptedChunkArray<N>;
    type SecretDataFixedStr<const N: usize> = EncryptedChunkFixedStr<N>;
    type SecretDataSlice = EncryptedChunkSlice;
    type SecretDataStr = EncryptedChunkStr;
  }
}

/// Long-lived sensitive data that uses mechanics provided by kernels.
///
/// If desired, you can directly use the `SD` implementations.
#[derive(Clone, Debug, Default)]
pub struct Secret<SD>(SD);

impl<SD> Secret<SD>
where
  SD: SecretData,
{
  /// A [`Secret::from_mut_with_rng`] version that uses a built-in RNG.
  #[inline]
  pub fn from_mut(data: &mut <SD::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    Ok(Self(SD::from_mut(data)?))
  }

  /// New instance where `data` will be zeroed regardless if an error occurred.
  #[inline]
  pub fn from_mut_with_rng<RNG>(
    data: &mut <SD::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(SD::from_mut_with_rng(data, rng)?))
  }

  /// A [`Secret::from_ref_with_rng`] version that uses a built-in RNG.
  #[inline]
  pub fn from_ref(data: &<SD::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    Ok(Self(SD::from_ref(data)?))
  }

  /// New instance where `data` is not zeroed. However, the source of `data` must be zeroed
  /// afterwards.
  #[inline]
  pub fn from_ref_with_rng<RNG>(
    data: &<SD::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(SD::from_ref_with_rng(data, rng)?))
  }

  /// Should be dropped as soon as possible and the associated result shouldn't be
  /// cloned into another location. Failing to do so will likely make the usage of this structure
  /// irrelevant and expensive.
  #[inline]
  pub fn peek(&self) -> crate::Result<SD::ReprSrc<'_>> {
    self.0.repr_src()
  }
}

impl<SD> Lease<Secret<SD>> for Secret<SD> {
  #[inline]
  fn lease(&self) -> &Secret<SD> {
    self
  }
}

impl<SD> SingleTypeStorage for Secret<SD> {
  type Item = SD;
}

impl<SD> TryFrom<String> for Secret<SD>
where
  SD: SecretData + TryFrom<String, Error = crate::Error>,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: String) -> crate::Result<Self> {
    Ok(Self(SD::try_from(value)?))
  }
}

#[cfg(test)]
mod tests {
  use crate::secret::SecretSlice;

  const DATA: [u8; 4] = [1, 2, 3, 4];

  #[cfg_attr(miri, ignore)]
  #[test]
  fn clone() {
    let mut data = DATA;
    let secret = SecretSlice::from_mut(&mut data).unwrap();
    let cloned = secret.clone();
    assert_eq!(&*secret.peek().unwrap(), &DATA);
    assert_eq!(&*cloned.peek().unwrap(), &DATA);
  }

  #[cfg_attr(miri, ignore)]
  #[test]
  fn peek() {
    let mut data = DATA;
    let secret = SecretSlice::from_mut(&mut data).unwrap();
    assert_eq!(&*secret.peek().unwrap(), &DATA);
  }
}
