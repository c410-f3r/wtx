use crate::{
  codec::{Base64Alphabet, base64_decode, decode_base64_into_buffer},
  collections::{FixedStr, ShortStrU8, VectorUsize},
  crypto::{
    AEAD_NONCE_LEN, AEAD_TAG_LEN, Aead as _, Aes256GcmGlobal, Hash as _, Sha256Global,
    gen_aead_nonce,
  },
  misc::{
    LeaseMut as _, SensitiveBytes, mlock_slice, munlock_slice, sum_slices_len, unlikely_unreachable,
  },
  rng::CryptoRng,
  secret::{ProtectedChunk, SecretData},
};
use alloc::string::String;
use core::{
  fmt::{Debug, Formatter},
  hint::cold_path,
  ops::Deref,
  range::Range,
};

// In theory a larger context is more secure but at the same time a binary with several secrets
// could cause trouble in restricted hardware.
const CTX_LEN: usize = 256;
const SECRET_LEN: usize = 32;

/// Encrypted chunk
pub struct EncryptedChunk {
  aead: ProtectedChunk,
  context: ProtectedChunk,
  salt: [u8; SECRET_LEN],
}

impl EncryptedChunk {
  /// A [`EncryptedChunk::from_mut_with_rng`] version that uses a built-in RNG.
  #[cfg(feature = "std")]
  #[inline]
  pub fn from_mut(data: &mut [u8]) -> crate::Result<Self> {
    use crate::rng::CryptoSeedableRng as _;
    Self::from_mut_with_rng(data, &mut crate::rng::ChaCha20::from_std_random()?)
  }

  /// New instance where `data` will be zeroed regardless if an error occurred.
  #[inline]
  pub fn from_mut_with_rng<RNG>(data: &mut [u8], rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    let mut context = ProtectedChunk::zeroed(CTX_LEN);
    let mut data_wrapper = SensitiveBytes::new(data);
    let mut salt = [0; SECRET_LEN];
    rng.fill_slice(&mut context);
    rng.fill_slice(&mut salt);
    let nonce = gen_aead_nonce(rng);
    let secret = gen_secret_key(&context, &salt);
    let tag = Aes256GcmGlobal::encrypt_in_place_parts(&[], nonce, &mut data_wrapper, &secret)?;
    let aead = gen_aead(&data_wrapper, nonce, tag)?;
    mlock_slice(&mut context)?;
    Ok(Self { aead, context, salt })
  }

  /// A [`EncryptedChunk::from_ref_with_rng`] version that uses a built-in RNG.
  #[cfg(feature = "std")]
  #[inline]
  pub fn from_ref(data: &[u8]) -> crate::Result<Self> {
    use crate::rng::CryptoSeedableRng as _;
    Self::from_ref_with_rng(data, &mut crate::rng::ChaCha20::from_std_random()?)
  }

  /// New instance where `data` is not zeroed. However, the source of `data` must be zeroed
  /// afterwards.
  #[inline]
  pub fn from_ref_with_rng<RNG>(data: &[u8], rng: &mut RNG) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    let mut context = ProtectedChunk::zeroed(CTX_LEN);
    let mut salt = [0; SECRET_LEN];
    rng.fill_slice(&mut context);
    rng.fill_slice(&mut salt);
    let nonce = gen_aead_nonce(rng);
    let secret = gen_secret_key(&context, &salt);
    let mut aead = VectorUsize::new();
    let _ = Aes256GcmGlobal::encrypt_to_buffer(&[], &mut aead, nonce, data, &secret)?;
    mlock_slice(&mut context)?;
    Ok(Self { aead: ProtectedChunk::from(aead.into_vec().into_boxed_slice()), context, salt })
  }

  /// Data
  #[inline]
  pub(crate) fn data(&self) -> crate::Result<(VectorUsize<u8>, Range<usize>)> {
    let mut buffer = VectorUsize::new();
    buffer.extend_from_copyable_slice(&self.aead)?;
    let (_, range) = Aes256GcmGlobal::decrypt_in_place(
      &[],
      buffer.lease_mut(),
      &gen_secret_key(&self.context, &self.salt),
    )?;
    Ok((buffer, range))
  }
}

impl Clone for EncryptedChunk {
  #[inline]
  #[track_caller]
  fn clone(&self) -> Self {
    let mut context = self.context.clone();
    if mlock_slice(&mut context).is_err() {
      unlikely_unreachable();
    }
    Self { aead: self.aead.clone(), context, salt: self.salt }
  }
}

impl Debug for EncryptedChunk {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("Secret").finish()
  }
}

impl Default for EncryptedChunk {
  #[inline]
  fn default() -> Self {
    Self {
      context: ProtectedChunk::zeroed(0),
      aead: ProtectedChunk::zeroed(0),
      salt: [0; SECRET_LEN],
    }
  }
}

impl Drop for EncryptedChunk {
  #[inline]
  fn drop(&mut self) {
    let _rslt = munlock_slice(&mut self.context);
    drop(SensitiveBytes::new(self.salt));
  }
}

#[inline]
#[rustfmt::skip]
fn gen_aead(
  encrypted: &SensitiveBytes<&mut [u8]>,
  nonce: [u8; AEAD_NONCE_LEN],
  tag: [u8; AEAD_TAG_LEN]
) -> crate::Result<ProtectedChunk> {
  let all_len = sum_slices_len([&nonce, &encrypted[..], &tag])?;
  let mut aead = ProtectedChunk::zeroed(all_len);
  let rest = if let Some((enc_nonce, rest)) = aead.split_first_chunk_mut::<AEAD_NONCE_LEN>() {
    enc_nonce.copy_from_slice(&nonce);
    rest
  } else {
    // Unreachable
    &mut []
  };
  if let Some((content, enc_tag)) = rest.split_last_chunk_mut::<AEAD_TAG_LEN>() {
    content.copy_from_slice(encrypted);
    enc_tag.copy_from_slice(&tag);
  }
  Ok(aead)
}

fn gen_secret_key(context: &[u8], salt: &[u8; SECRET_LEN]) -> SensitiveBytes<[u8; SECRET_LEN]> {
  SensitiveBytes::new(Sha256Global::digest([context, &salt[..]]))
}

/// An [`EncryptedChunk`] that represents a fixed-size array of secret bytes.
#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct EncryptedChunkArray<const N: usize>(EncryptedChunk);
impl<const N: usize> SecretData for EncryptedChunkArray<N> {
  type ReprSrc<'this> = EncryptedChunkArrayReprSrc<N>;

  #[inline]
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EncryptedChunk::from_mut_with_rng(data, rng)?))
  }

  #[inline]
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EncryptedChunk::from_ref_with_rng(data, rng)?))
  }

  #[inline]
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>> {
    let (buffer, range) = self.0.data()?;
    Ok(EncryptedChunkArrayReprSrc(SensitiveBytes::new(buffer), range))
  }
}
impl<const N: usize> TryFrom<String> for EncryptedChunkArray<N> {
  type Error = crate::Error;

  #[inline]
  fn try_from(value: String) -> crate::Result<Self> {
    let sensible_value = SensitiveBytes::new(value);
    let mut data = SensitiveBytes::new([0; N]);
    let len = base64_decode(Base64Alphabet::Standard, sensible_value.as_bytes(), &mut *data)?.len();
    if len != N {
      return Err(crate::Error::UnexpectedBytes {
        length: len.try_into().unwrap_or(u16::MAX),
        ty: ShortStrU8::new_truncated_u8("EncryptedChunkArray"),
      });
    }
    Self::from_mut(&mut data)
  }
}
/// Temporary plaintext guard for [`EncryptedChunkArray`].
#[derive(Debug)]
pub struct EncryptedChunkArrayReprSrc<const N: usize>(
  SensitiveBytes<VectorUsize<u8>>,
  Range<usize>,
);
impl<const N: usize> AsRef<[u8; N]> for EncryptedChunkArrayReprSrc<N> {
  #[inline]
  fn as_ref(&self) -> &[u8; N] {
    self
  }
}
impl<const N: usize> Deref for EncryptedChunkArrayReprSrc<N> {
  type Target = [u8; N];

  #[inline]
  fn deref(&self) -> &Self::Target {
    let slice = self.0.get(self.1).unwrap_or_default();
    if let Some(elem) = slice.as_array() {
      elem
    } else {
      //  See the `Deref` implementation of `MemFdSecretArrayReprSrc`.
      cold_path();
      &[0; N]
    }
  }
}

/// An [`EncryptedChunk`] that represents a fixed-size UTF-8 secret string.
#[derive(Clone, Debug, Default)]
#[repr(transparent)]
pub struct EncryptedChunkFixedStr<const N: usize>(EncryptedChunk);
impl<const N: usize> SecretData for EncryptedChunkFixedStr<N> {
  type ReprSrc<'this> = EncryptedChunkFixedStrReprSrc<N>;

  #[inline]
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    // SAFETY: `data` is zeroed by `EncryptedChunk` and since all zeros are ASCII, the conversion
    //         is safe.
    let bytes = unsafe { data.as_str_mut().as_bytes_mut() };
    Ok(Self(EncryptedChunk::from_mut_with_rng(bytes, rng)?))
  }

  #[inline]
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EncryptedChunk::from_ref_with_rng(data.as_str().as_bytes(), rng)?))
  }

  #[inline]
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>> {
    let (buffer, range) = self.0.data()?;
    Ok(EncryptedChunkFixedStrReprSrc(SensitiveBytes::new(buffer), range))
  }
}
impl<const N: usize> TryFrom<String> for EncryptedChunkFixedStr<N> {
  type Error = crate::Error;

  #[inline]
  fn try_from(value: String) -> crate::Result<Self> {
    let sensible_value = SensitiveBytes::new(value);
    let mut data = FixedStr::try_from(sensible_value.as_str())?;
    Self::from_mut(&mut data)
  }
}
/// Temporary plaintext guard for [`EncryptedChunkFixedStr`].
#[derive(Debug)]
pub struct EncryptedChunkFixedStrReprSrc<const N: usize>(
  SensitiveBytes<VectorUsize<u8>>,
  Range<usize>,
);
impl<const N: usize> AsRef<FixedStr<N>> for EncryptedChunkFixedStrReprSrc<N> {
  #[inline]
  fn as_ref(&self) -> &FixedStr<N> {
    self
  }
}
impl<const N: usize> Deref for EncryptedChunkFixedStrReprSrc<N> {
  type Target = FixedStr<N>;

  #[inline]
  fn deref(&self) -> &Self::Target {
    let slice = self.0.get(self.1).unwrap_or_default();
    if let Some(elem) = slice.as_array::<N>() {
      // SAFETY: The bytes of a fixed-size secret string are always UTF-8
      unsafe { FixedStr::from_bytes_array_ref_unchecked(elem) }
    } else {
      // See the `Deref` implementation of `MemFdSecretArrayReprSrc`.
      cold_path();
      // SAFETY: An array of zeros is valid UTF-8
      unsafe { FixedStr::from_bytes_array_ref_unchecked(&[0; N]) }
    }
  }
}

/// An [`EncryptedChunk`] that represents a dynamically-sized slice of secret bytes.
#[derive(Clone, Debug, Default)]
#[repr(transparent)]
pub struct EncryptedChunkSlice(EncryptedChunk);
impl SecretData for EncryptedChunkSlice {
  type ReprSrc<'this> = EncryptedChunkSliceReprSrc;

  #[inline]
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EncryptedChunk::from_mut_with_rng(data, rng)?))
  }

  #[inline]
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EncryptedChunk::from_ref_with_rng(data, rng)?))
  }

  #[inline]
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>> {
    let (buffer, range) = self.0.data()?;
    Ok(EncryptedChunkSliceReprSrc(SensitiveBytes::new(buffer), range))
  }
}
impl TryFrom<String> for EncryptedChunkSlice {
  type Error = crate::Error;

  #[inline]
  fn try_from(value: String) -> crate::Result<Self> {
    let sensible_value = SensitiveBytes::new(value);
    let mut data = SensitiveBytes::new(VectorUsize::new());
    let _ = decode_base64_into_buffer(&mut *data, sensible_value.as_bytes())?;
    Self::from_mut(&mut data)
  }
}
/// Temporary plaintext guard for [`EncryptedChunkSlice`].
#[derive(Debug)]
pub struct EncryptedChunkSliceReprSrc(SensitiveBytes<VectorUsize<u8>>, Range<usize>);
impl AsRef<[u8]> for EncryptedChunkSliceReprSrc {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    self
  }
}
impl Deref for EncryptedChunkSliceReprSrc {
  type Target = [u8];

  #[inline]
  fn deref(&self) -> &Self::Target {
    self.0.get(self.1).unwrap_or_default()
  }
}

/// An [`EncryptedChunk`] that represents a valid UTF-8 secret string.
#[derive(Clone, Debug, Default)]
#[repr(transparent)]
pub struct EncryptedChunkStr(EncryptedChunk);
impl SecretData for EncryptedChunkStr {
  type ReprSrc<'this> = EncryptedChunkStrReprSrc;

  #[inline]
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    // SAFETY: `data` is zeroed by `EncryptedChunk` and since zeros are ASCII, the conversion
    //         is safe.
    let bytes = unsafe { data.as_bytes_mut() };
    Ok(Self(EncryptedChunk::from_mut_with_rng(bytes, rng)?))
  }

  #[inline]
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    rng: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Ok(Self(EncryptedChunk::from_ref_with_rng(data.as_bytes(), rng)?))
  }

  #[inline]
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>> {
    let (buffer, range) = self.0.data()?;
    Ok(EncryptedChunkStrReprSrc(SensitiveBytes::new(buffer), range))
  }
}
impl TryFrom<String> for EncryptedChunkStr {
  type Error = crate::Error;

  #[inline]
  fn try_from(mut value: String) -> crate::Result<Self> {
    Self::from_mut(value.as_mut_str())
  }
}

/// Temporary plaintext guard for [`EncryptedChunkStr`].
#[derive(Debug)]
pub struct EncryptedChunkStrReprSrc(SensitiveBytes<VectorUsize<u8>>, Range<usize>);
impl AsRef<str> for EncryptedChunkStrReprSrc {
  #[inline]
  fn as_ref(&self) -> &str {
    self
  }
}
impl Deref for EncryptedChunkStrReprSrc {
  type Target = str;

  #[inline]
  fn deref(&self) -> &Self::Target {
    let bytes = self.0.get(self.1).unwrap_or_default();
    // SAFETY: The bytes of this instance have the same layout of the bytes used when constructing
    unsafe { str::from_utf8_unchecked(bytes) }
  }
}
