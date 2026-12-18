// Unaligned reads are UB if references are involved but in this scenario fields are copied
// by value.

use crate::{
  collections::{LinearStorageLen, Vector},
  misc::{Lease, LeaseMut, unlikely_unreachable},
};
use alloc::{boxed::Box, vec::Vec};
use core::{
  borrow::Borrow,
  fmt::{Debug, Formatter},
  hash::{Hash, Hasher},
  mem::ManuallyDrop,
  ops::{Deref, DerefMut},
  ptr::{self, NonNull},
  slice,
};

/// [`ShortBoxSlice`] with a capacity limited by `u8`.
pub type ShortBoxSliceU8<T> = ShortBoxSlice<u8, T>;
/// [`ShortBoxSlice`] with a capacity limited by `u16`.
pub type ShortBoxSliceU16<T> = ShortBoxSlice<u16, T>;
/// [`ShortBoxSlice`] with a capacity limited by `u32`.
pub type ShortBoxSliceU32<T> = ShortBoxSlice<u32, T>;

/// An unaligned structure that has 9~10 bytes in `x86_64`. Useful in places where a bunch of
/// standard slices would take too much space.
#[expect(clippy::repr_packed_without_abi, reason = "not intended for FFI")]
#[repr(packed)]
pub struct ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  ptr: NonNull<T>,
  len: L,
}

impl<L, T> ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  const CHECK_LEN: () = { assert!(L::BYTES_LEN <= 4) };

  /// Throws an error if the length is greater than the chosen capacity.
  #[inline]
  pub fn from_box(data: Box<[T]>) -> crate::Result<Self> {
    const { Self::CHECK_LEN }
    let _len = L::from_usize(data.len())?;
    // SAFETY: The length has been checked aboved.
    Ok(unsafe { Self::from_box_unchecked(data) })
  }

  /// Constructs a new instance around the elements of `data`.
  ///
  /// # Safety
  ///
  /// * `data` must be within the bounds of the chosen capacity.
  #[inline]
  pub unsafe fn from_box_unchecked(data: Box<[T]>) -> Self {
    const { Self::CHECK_LEN }
    // SAFETY: Up to the user
    let len = unsafe { L::from_usize(data.len()).unwrap_unchecked() };
    // SAFETY: `Box` is guaranteed to be non-null.
    let ptr = unsafe { NonNull::new_unchecked(Box::into_raw(data).cast()) };
    Self { ptr, len }
  }

  /// If there are no elements
  #[inline]
  pub fn is_empty(&self) -> bool {
    let len = self.len;
    len == L::ZERO
  }

  /// Length
  #[inline]
  pub const fn len(&self) -> L {
    self.len
  }
}

impl<L, T> Borrow<[T]> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn borrow(&self) -> &[T] {
    self
  }
}

impl<L, T> Lease<[T]> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn lease(&self) -> &[T] {
    self
  }
}
impl<L, T> LeaseMut<[T]> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn lease_mut(&mut self) -> &mut [T] {
    self
  }
}

impl<L, T> AsMut<[T]> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn as_mut(&mut self) -> &mut [T] {
    self
  }
}

impl<L, T> AsRef<[T]> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn as_ref(&self) -> &[T] {
    self
  }
}

impl<L, T> Clone for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
  T: Clone,
{
  #[inline]
  fn clone(&self) -> Self {
    let slice = &**self;
    match slice.to_vec().try_into() {
      Err(_err) => unlikely_unreachable(),
      Ok(elem) => elem,
    }
  }
}

impl<L, T> Debug for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
  T: Debug,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    (**self).fmt(f)
  }
}

impl<L, T> Default for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn default() -> Self {
    Self { ptr: NonNull::dangling(), len: L::ZERO }
  }
}

impl<L, T> Deref for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  type Target = [T];

  #[inline]
  fn deref(&self) -> &Self::Target {
    let ptr = self.ptr;
    let len = self.len;
    // SAFETY: pointer and length come from an allocated slice
    unsafe { slice::from_raw_parts(ptr.as_ptr(), len.usize()) }
  }
}

impl<L, T> DerefMut for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn deref_mut(&mut self) -> &mut Self::Target {
    let ptr = self.ptr;
    let len = self.len;
    // SAFETY: pointer and length come from an allocated slice
    unsafe { slice::from_raw_parts_mut(ptr.as_ptr(), len.usize()) }
  }
}

impl<L, T> Drop for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn drop(&mut self) {
    let ptr = self.ptr;
    let len = self.len;
    if len == L::ZERO {
      return;
    }
    let slice = ptr::slice_from_raw_parts_mut(ptr.as_ptr(), len.usize());
    // SAFETY: the instance was constructed from a valid `Box`.
    drop(unsafe { Box::from_raw(slice) });
  }
}

impl<L, T> Eq for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
  T: Eq,
{
}

impl<L, T> Hash for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
  T: Hash,
{
  #[inline]
  fn hash<H>(&self, state: &mut H)
  where
    H: Hasher,
  {
    (**self).hash(state);
  }
}

impl<L, T> IntoIterator for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  type Item = T;
  type IntoIter = alloc::vec::IntoIter<T>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    Vec::from(self).into_iter()
  }
}

impl<'any, L, T> IntoIterator for &'any ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  type Item = &'any T;
  type IntoIter = slice::Iter<'any, T>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.iter()
  }
}

impl<'any, L, T> IntoIterator for &'any mut ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  type Item = &'any mut T;
  type IntoIter = slice::IterMut<'any, T>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.iter_mut()
  }
}

impl<L, T> PartialEq for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
  T: PartialEq,
{
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    **self == **other
  }
}

impl<L, T> From<ShortBoxSlice<L, T>> for Box<[T]>
where
  L: LinearStorageLen,
{
  #[inline]
  fn from(value: ShortBoxSlice<L, T>) -> Self {
    Vec::<T>::from(value).into_boxed_slice()
  }
}

impl<L, T> From<ShortBoxSlice<L, T>> for Vec<T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn from(value: ShortBoxSlice<L, T>) -> Self {
    let instance = ManuallyDrop::new(value);
    let len = instance.len;
    let ptr = instance.ptr;
    // SAFETY: pointer and length came from a valid box where the capacity equals the length
    unsafe { Vec::from_raw_parts(ptr.as_ptr(), len.usize(), len.usize()) }
  }
}

impl<L, T> TryFrom<&[T]> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
  T: Clone,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &[T]) -> Result<Self, Self::Error> {
    Vec::<T>::from(value).try_into()
  }
}

impl<L, T, const N: usize> TryFrom<[T; N]> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: [T; N]) -> Result<Self, Self::Error> {
    Self::try_from(Vec::from(value))
  }
}

impl<L, T> TryFrom<Box<[T]>> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: Box<[T]>) -> Result<Self, Self::Error> {
    Self::from_box(value)
  }
}

impl<L, T> TryFrom<Vec<T>> for ShortBoxSlice<L, T>
where
  L: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: Vec<T>) -> Result<Self, Self::Error> {
    Self::from_box(value.into())
  }
}

impl<L0, L1, T> TryFrom<Vector<L0, T>> for ShortBoxSlice<L1, T>
where
  L0: LinearStorageLen,
  L1: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: Vector<L0, T>) -> Result<Self, Self::Error> {
    value.into_vec().try_into()
  }
}

// SAFETY: pointer is not used to perform mutable operations behaving like a slice
unsafe impl<L, T: Send> Send for ShortBoxSlice<L, T> where L: LinearStorageLen {}
// SAFETY: pointer is not used to perform mutable operations behaving like a slice
unsafe impl<L, T: Sync> Sync for ShortBoxSlice<L, T> where L: LinearStorageLen {}

#[cfg(test)]
mod tests {
  use crate::collections::ShortBoxSliceU8;
  use alloc::boxed::Box;

  #[test]
  fn new() {
    let data = [1, 2];
    let instance = ShortBoxSliceU8::from_box(Box::new(data)).unwrap();
    assert_eq!(&*instance, data);
  }
}

#[cfg(feature = "serde")]
mod serde {
  use crate::collections::{LinearStorageLen, ShortBoxSlice, Vector};
  use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

  impl<'de, L, T> Deserialize<'de> for ShortBoxSlice<L, T>
  where
    L: LinearStorageLen,
    T: Deserialize<'de>,
  {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let string = Vector::<L, T>::deserialize(deserializer)?;
      string.try_into().map_err(D::Error::custom)
    }
  }

  impl<L, T> Serialize for ShortBoxSlice<L, T>
  where
    L: LinearStorageLen,
    T: Serialize,
  {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serializer.collect_seq(self.iter())
    }
  }
}
