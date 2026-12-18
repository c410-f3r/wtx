use crate::{
  codec::{Base64Alphabet, base64_decode, decode_base64_into_buffer},
  collections::{FixedStr, ShortStrU8, VectorUsize},
  misc::{SensitiveBytes, unlikely_unreachable},
  rng::CryptoRng,
  secret::SecretData,
};
use alloc::string::String;
use core::{
  fmt::{Debug, Formatter},
  hint::cold_path,
  mem::DropGuard,
  ops::{Deref, DerefMut},
  ptr::{self, NonNull},
  slice, str,
};
use libc::O_CLOEXEC;

/// `memfd_secret`
pub struct MemFdSecret {
  len: usize,
  ptr: NonNull<u8>,
}

impl MemFdSecret {
  /// New instance where `bytes` will be zeroed regardless if an error occurred.
  #[inline]
  pub fn from_mut(bytes: &mut [u8], cloexec: bool) -> Option<Self> {
    let bytes_sb = SensitiveBytes::new(bytes);
    Self::from_bytes(&bytes_sb, cloexec)
  }

  /// New instance where `bytes` is not zeroed. However, the source of `bytes` must be zeroed
  /// afterwards.
  #[inline]
  pub fn from_ref(bytes: &[u8], cloexec: bool) -> Option<Self> {
    Self::from_bytes(bytes, cloexec)
  }

  fn from_bytes(bytes: &[u8], cloexec: bool) -> Option<Self> {
    let len = bytes.len();
    if len == 0 {
      return Some(Self::default());
    }
    // SAFETY: This module is only accessible in linux hosts
    let fd = unsafe {
      let arg = if cloexec { O_CLOEXEC } else { 0 };
      libc::syscall(libc::SYS_memfd_secret, arg)
    };
    if fd == -1 {
      return None;
    }
    let fd_int: libc::c_int = fd.try_into().ok()?;
    let _guard = DropGuard::new(fd_int, |local_fd| {
      // SAFETY: Only called after a syscall was performed
      unsafe {
        let _ = libc::close(local_fd);
      }
    });
    // SAFETY: `fd_int` originates from the newly allocated `fd`
    if unsafe { libc::ftruncate(fd_int, len.try_into().ok()?) } != 0 {
      return None;
    }
    // SAFETY: `fd_int` originates from the newly allocated `fd`
    let dst = unsafe {
      libc::mmap(
        ptr::null_mut(),
        len,
        libc::PROT_READ | libc::PROT_WRITE,
        libc::MAP_SHARED,
        fd_int,
        0,
      )
    };
    if dst == libc::MAP_FAILED {
      return None;
    }
    let dst_ptr = dst.cast::<u8>();
    // SAFETY: `dst_ptr` is a fresh valid mapping and both pointers have `len` bytes
    unsafe {
      ptr::copy_nonoverlapping(bytes.as_ptr(), dst_ptr, len);
    }
    Some(Self {
      // Safety: `dst_ptr` is non-null because `mmap` succeeded
      ptr: unsafe { NonNull::new_unchecked(dst_ptr) },
      len,
    })
  }
}

impl AsRef<[u8]> for MemFdSecret {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    self
  }
}

impl Clone for MemFdSecret {
  #[inline]
  #[track_caller]
  fn clone(&self) -> Self {
    match Self::from_bytes(self, true) {
      None => unlikely_unreachable(),
      Some(elem) => elem,
    }
  }
}

impl Debug for MemFdSecret {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("MemFdSecret").finish()
  }
}

impl Default for MemFdSecret {
  #[inline]
  fn default() -> Self {
    Self { len: 0, ptr: NonNull::dangling() }
  }
}

impl Deref for MemFdSecret {
  type Target = [u8];

  #[inline]
  fn deref(&self) -> &Self::Target {
    // SAFETY: length is exactly what was successfully mapped
    unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
  }
}

impl DerefMut for MemFdSecret {
  #[inline]
  fn deref_mut(&mut self) -> &mut Self::Target {
    // SAFETY: length is exactly what was successfully mapped
    unsafe { slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
  }
}

impl Drop for MemFdSecret {
  #[inline]
  fn drop(&mut self) {
    drop(SensitiveBytes::new(&mut **self));
    if self.len > 0 {
      // SAFETY: Instance was created with `mmap` using the same pointer and length
      unsafe {
        let _ = libc::munmap(self.ptr.as_ptr().cast(), self.len);
      }
    }
  }
}

// SAFETY: There is no method that gives mutable access in immutable contexts
unsafe impl Send for MemFdSecret {}

// SAFETY: There is no method that gives mutable access in immutable contexts
unsafe impl Sync for MemFdSecret {}

/// A [`MemFdSecret`] that represents a fixed-size array of secret bytes.
#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct MemFdSecretArray<const N: usize>(MemFdSecret);
impl<const N: usize> SecretData for MemFdSecretArray<N> {
  type ReprSrc<'this> = MemFdSecretArrayReprSrc<'this, N>;

  #[inline]
  fn from_mut(data: &mut <Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    Ok(Self(
      MemFdSecret::from_mut(data.as_mut_slice(), true)
        .ok_or(crate::Error::UnsupportedLinuxKernel)?,
    ))
  }

  #[inline]
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    _: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Self::from_mut(data)
  }

  #[inline]
  fn from_ref(data: &<Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    Ok(Self(MemFdSecret::from_ref(data, true).ok_or(crate::Error::UnsupportedLinuxKernel)?))
  }

  #[inline]
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    _: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Self::from_ref(data)
  }

  #[inline]
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>> {
    Ok(MemFdSecretArrayReprSrc(&self.0))
  }
}
impl<const N: usize> TryFrom<String> for MemFdSecretArray<N> {
  type Error = crate::Error;

  #[inline]
  fn try_from(value: String) -> crate::Result<Self> {
    let sensible_value = SensitiveBytes::new(value);
    let mut data = SensitiveBytes::new([0; N]);
    let len = base64_decode(Base64Alphabet::Standard, sensible_value.as_bytes(), &mut *data)?.len();
    if len != N {
      return Err(crate::Error::UnexpectedBytes {
        length: len.try_into().unwrap_or(u16::MAX),
        ty: ShortStrU8::new_truncated_u8("MemFdSecretArray"),
      });
    }
    Self::from_mut(&mut data)
  }
}
impl<const N: usize> Default for MemFdSecretArray<N> {
  #[inline]
  fn default() -> Self {
    Self(MemFdSecret::default())
  }
}
/// Temporary plaintext guard for [`MemFdSecretArray`].
#[derive(Debug)]
pub struct MemFdSecretArrayReprSrc<'sd, const N: usize>(&'sd MemFdSecret);
impl<const N: usize> AsRef<[u8; N]> for MemFdSecretArrayReprSrc<'_, N> {
  #[inline]
  fn as_ref(&self) -> &[u8; N] {
    self
  }
}
impl<const N: usize> Deref for MemFdSecretArrayReprSrc<'_, N> {
  type Target = [u8; N];

  #[inline]
  fn deref(&self) -> &Self::Target {
    if let Some(elem) = self.0.as_array() {
      elem
    } else {
      // Real instances will never reach this branch, it only exists because of the default
      // implementation.
      //
      // It is not possible to create a static default array with zeros in the default
      // implementation, so another approach could be the creation of a large array. For example,
      // Create a `[0; 1024]` and then const-assert that `N <= 1024` at the instantiation level.
      cold_path();
      &[0; N]
    }
  }
}

/// A [`MemFdSecret`] that represents a fixed-size UTF-8 secret string.
#[derive(Clone, Debug, Default)]
#[repr(transparent)]
pub struct MemFdSecretFixedStr<const N: usize>(MemFdSecret);
impl<const N: usize> SecretData for MemFdSecretFixedStr<N> {
  type ReprSrc<'this> = MemFdSecretFixedStrReprSrc<'this, N>;

  #[inline]
  fn from_mut(data: &mut <Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    // SAFETY: `data` is zeroed by `MemFdSecret` and since all zeros are ASCII, the conversion
    //         is safe.
    let bytes = unsafe { data.as_str_mut().as_bytes_mut() };
    Ok(Self(MemFdSecret::from_mut(bytes, true).ok_or(crate::Error::UnsupportedLinuxKernel)?))
  }

  #[inline]
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    _: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Self::from_mut(data)
  }

  #[inline]
  fn from_ref(data: &<Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    Ok(Self(
      MemFdSecret::from_ref(data.as_str().as_bytes(), true)
        .ok_or(crate::Error::UnsupportedLinuxKernel)?,
    ))
  }

  #[inline]
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    _: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Self::from_ref(data)
  }

  #[inline]
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>> {
    Ok(MemFdSecretFixedStrReprSrc(&self.0))
  }
}
impl<const N: usize> TryFrom<String> for MemFdSecretFixedStr<N> {
  type Error = crate::Error;

  #[inline]
  fn try_from(value: String) -> crate::Result<Self> {
    let sensible_value = SensitiveBytes::new(value);
    let mut data = FixedStr::try_from(sensible_value.as_str())?;
    Self::from_mut(&mut data)
  }
}
/// Temporary plaintext guard for [`MemFdSecretFixedStr`].
#[derive(Debug)]
pub struct MemFdSecretFixedStrReprSrc<'sd, const N: usize>(&'sd MemFdSecret);
impl<const N: usize> AsRef<FixedStr<N>> for MemFdSecretFixedStrReprSrc<'_, N> {
  #[inline]
  fn as_ref(&self) -> &FixedStr<N> {
    self
  }
}
impl<const N: usize> Deref for MemFdSecretFixedStrReprSrc<'_, N> {
  type Target = FixedStr<N>;

  #[inline]
  fn deref(&self) -> &Self::Target {
    if let Some(elem) = self.0.as_array::<N>() {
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

/// A [`MemFdSecret`] that represents a dynamically-sized slice of secret bytes.
#[derive(Clone, Debug, Default)]
#[repr(transparent)]
pub struct MemFdSecretSlice(MemFdSecret);
impl SecretData for MemFdSecretSlice {
  type ReprSrc<'this> = MemFdSecretSliceReprSrc<'this>;

  #[inline]
  fn from_mut(data: &mut <Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    Ok(Self(MemFdSecret::from_mut(data, true).ok_or(crate::Error::UnsupportedLinuxKernel)?))
  }

  #[inline]
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    _: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Self::from_mut(data)
  }

  #[inline]
  fn from_ref(data: &<Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    Ok(Self(MemFdSecret::from_ref(data, true).ok_or(crate::Error::UnsupportedLinuxKernel)?))
  }

  #[inline]
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    _: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Self::from_ref(data)
  }

  #[inline]
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>> {
    Ok(MemFdSecretSliceReprSrc(&self.0))
  }
}
impl TryFrom<String> for MemFdSecretSlice {
  type Error = crate::Error;

  #[inline]
  fn try_from(value: String) -> crate::Result<Self> {
    let sensible_value = SensitiveBytes::new(value);
    let mut data = SensitiveBytes::new(VectorUsize::new());
    let _ = decode_base64_into_buffer(&mut *data, sensible_value.as_bytes())?;
    Self::from_mut(&mut data)
  }
}
/// Temporary plaintext guard for [`MemFdSecretSlice`].
#[derive(Debug)]
pub struct MemFdSecretSliceReprSrc<'sd>(&'sd MemFdSecret);
impl AsRef<[u8]> for MemFdSecretSliceReprSrc<'_> {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    self
  }
}
impl Deref for MemFdSecretSliceReprSrc<'_> {
  type Target = [u8];

  #[inline]
  fn deref(&self) -> &Self::Target {
    self.0
  }
}

/// A [`MemFdSecret`] that represents a valid UTF-8 secret string.
#[derive(Clone, Debug, Default)]
#[repr(transparent)]
pub struct MemFdSecretStr(MemFdSecret);
impl SecretData for MemFdSecretStr {
  type ReprSrc<'this> = MemFdSecretStrReprSrc<'this>;

  #[inline]
  fn from_mut(data: &mut <Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    // SAFETY: `data` is zeroed by `MemFdSecret` and since are zeros are ASCII, the conversion
    //         is safe.
    let bytes = unsafe { data.as_bytes_mut() };
    Ok(Self(MemFdSecret::from_mut(bytes, true).ok_or(crate::Error::UnsupportedLinuxKernel)?))
  }

  #[inline]
  fn from_mut_with_rng<RNG>(
    data: &mut <Self::ReprSrc<'_> as Deref>::Target,
    _: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Self::from_mut(data)
  }

  #[inline]
  fn from_ref(data: &<Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self> {
    Ok(Self(
      MemFdSecret::from_ref(data.as_bytes(), true).ok_or(crate::Error::UnsupportedLinuxKernel)?,
    ))
  }

  #[inline]
  fn from_ref_with_rng<RNG>(
    data: &<Self::ReprSrc<'_> as Deref>::Target,
    _: &mut RNG,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    Self::from_ref(data)
  }

  #[inline]
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>> {
    Ok(MemFdSecretStrReprSrc(&self.0))
  }
}
impl TryFrom<String> for MemFdSecretStr {
  type Error = crate::Error;

  #[inline]
  fn try_from(mut value: String) -> crate::Result<Self> {
    Self::from_mut(value.as_mut_str())
  }
}
/// Temporary plaintext guard for [`MemFdSecretStr`].
#[derive(Debug)]
pub struct MemFdSecretStrReprSrc<'sd>(&'sd MemFdSecret);
impl AsRef<str> for MemFdSecretStrReprSrc<'_> {
  #[inline]
  fn as_ref(&self) -> &str {
    self
  }
}
impl Deref for MemFdSecretStrReprSrc<'_> {
  type Target = str;

  #[inline]
  fn deref(&self) -> &Self::Target {
    // SAFETY: The bytes of this instance have the same layout of the bytes used when constructing
    unsafe { str::from_utf8_unchecked(self.0) }
  }
}
