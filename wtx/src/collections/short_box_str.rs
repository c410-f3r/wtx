use crate::{
  collections::{LinearStorageLen, ShortBoxSlice},
  misc::{Lease, LeaseMut, from_utf8_basic},
};
use alloc::{boxed::Box, string::String, vec::Vec};
use core::{
  borrow::Borrow,
  fmt::{Debug, Display, Formatter},
  hash::{Hash, Hasher},
  ops::{Deref, DerefMut},
  str::{self, FromStr},
};

/// [`ShortBoxStr`] with a capacity limited by `u8`.
pub type ShortBoxStrU8 = ShortBoxStr<u8>;
/// [`ShortBoxStr`] with a capacity limited by `u16`.
pub type ShortBoxStrU16 = ShortBoxStr<u16>;
/// [`ShortBoxStr`] with a capacity limited by `u32`.
pub type ShortBoxStrU32 = ShortBoxStr<u32>;

/// An unaligned structure that has 9~10 bytes in `x86_64`. Useful in places where a bunch of
/// standard slices would take too much space.
#[derive(Default)]
pub struct ShortBoxStr<L>(ShortBoxSlice<L, u8>)
where
  L: LinearStorageLen;

impl<L> ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  /// Throws an error if the length is greater than the chosen capacity or `data` is not UTF-8,
  #[inline]
  pub fn from_box_bytes(data: Box<[u8]>) -> crate::Result<Self> {
    let _str = from_utf8_basic(&data)?;
    Ok(Self(ShortBoxSlice::from_box(data)?))
  }

  /// Constructs a new instance around the elements of `data`.
  ///
  /// # SAFETY
  ///
  /// * `data` must be within the bounds of the chosen capacity and `data` also must be UTF-8.
  #[inline]
  pub unsafe fn from_box_bytes_unchecked(data: Box<[u8]>) -> Self {
    // SAFETY: Up to the user
    Self(unsafe { ShortBoxSlice::from_box_unchecked(data) })
  }

  /// Throws an error if the length is greater than the chosen capacity.
  #[inline]
  pub fn from_box_str(data: Box<str>) -> crate::Result<Self> {
    Ok(Self(ShortBoxSlice::from_box(data.into_boxed_bytes())?))
  }

  /// As a string slice
  #[inline]
  pub fn as_str(&self) -> &str {
    self
  }

  /// Underlying byte slice
  #[inline]
  pub fn into_short_slice(self) -> ShortBoxSlice<L, u8> {
    self.0
  }

  /// Length
  #[inline]
  pub const fn len(&self) -> L {
    self.0.len()
  }
}

impl<L> Lease<str> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn lease(&self) -> &str {
    self
  }
}

impl<L> LeaseMut<str> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn lease_mut(&mut self) -> &mut str {
    self
  }
}

impl<L> AsRef<str> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn as_ref(&self) -> &str {
    self
  }
}

impl<L> Borrow<str> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn borrow(&self) -> &str {
    self
  }
}

impl<L> Clone for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}

impl<L> Debug for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(self)
  }
}

impl<L> Deref for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  type Target = str;

  #[inline]
  fn deref(&self) -> &Self::Target {
    // SAFETY: Constructors only accept strings
    unsafe { str::from_utf8_unchecked(&self.0) }
  }
}

impl<L> DerefMut for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn deref_mut(&mut self) -> &mut Self::Target {
    // SAFETY: Constructors only accept strings
    unsafe { str::from_utf8_unchecked_mut(&mut self.0) }
  }
}

impl<L> Display for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(self)
  }
}

impl<L> Eq for ShortBoxStr<L> where L: LinearStorageLen {}

impl<L> From<ShortBoxStr<L>> for Box<str>
where
  L: LinearStorageLen,
{
  #[inline]
  fn from(value: ShortBoxStr<L>) -> Self {
    String::from(value).into_boxed_str()
  }
}

impl<L> From<ShortBoxStr<L>> for String
where
  L: LinearStorageLen,
{
  #[inline]
  fn from(value: ShortBoxStr<L>) -> Self {
    // SAFETY: Instance has valid UTF-8 data
    unsafe { String::from_utf8_unchecked(Vec::from(value.0)) }
  }
}

impl<L> From<ShortBoxStr<L>> for Vec<u8>
where
  L: LinearStorageLen,
{
  #[inline]
  fn from(value: ShortBoxStr<L>) -> Self {
    Vec::from(value.0)
  }
}

impl<L> FromStr for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  type Err = crate::Error;

  #[inline]
  fn from_str(value: &str) -> Result<Self, Self::Err> {
    value.try_into()
  }
}

impl<L> Hash for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn hash<H>(&self, state: &mut H)
  where
    H: Hasher,
  {
    (**self).hash(state);
  }
}

impl<L> Ord for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn cmp(&self, other: &Self) -> core::cmp::Ordering {
    self.as_str().cmp(other.as_str())
  }
}

impl<L> PartialEq for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    **self == **other
  }
}

impl<L> PartialOrd for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  #[inline]
  fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
    Some(self.cmp(other))
  }
}

impl<L> TryFrom<&[u8]> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
    String::from(from_utf8_basic(value)?).try_into()
  }
}

impl<L, const N: usize> TryFrom<[u8; N]> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: [u8; N]) -> Result<Self, Self::Error> {
    Self::try_from(String::try_from(Vec::from(value))?)
  }
}

impl<L> TryFrom<&str> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: &str) -> Result<Self, Self::Error> {
    String::from(value).try_into()
  }
}

impl<L> TryFrom<Box<str>> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: Box<str>) -> Result<Self, Self::Error> {
    Self::from_box_str(value)
  }
}

impl<L> TryFrom<String> for ShortBoxStr<L>
where
  L: LinearStorageLen,
{
  type Error = crate::Error;

  #[inline]
  fn try_from(value: String) -> Result<Self, Self::Error> {
    Self::from_box_str(value.into())
  }
}

#[cfg(feature = "serde")]
mod serde {
  use crate::collections::{LinearStorageLen, ShortBoxStr};
  use alloc::string::String;
  use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

  impl<'de, L> Deserialize<'de> for ShortBoxStr<L>
  where
    L: LinearStorageLen,
  {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let string = String::deserialize(deserializer)?;
      string.try_into().map_err(D::Error::custom)
    }
  }

  impl<L> Serialize for ShortBoxStr<L>
  where
    L: LinearStorageLen,
  {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serializer.serialize_str(self)
    }
  }
}
