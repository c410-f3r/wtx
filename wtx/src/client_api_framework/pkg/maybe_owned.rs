use crate::collections::{ArrayStr, ArrayVector, ArrayVectorCopy, LinearStorageLen, Str, Vector};
use alloc::{boxed::Box, string::String, vec::Vec};

/// Used in type generic responses that can or can not have associated lifetimes. For example,
/// `T: AsRef<str>`.
pub trait MaybeOwned<'de> {
  /// Concrete type.
  type Ty;
}

impl<'de, T> MaybeOwned<'de> for &[T]
where
  T: 'de,
{
  type Ty = &'de [T];
}

impl<'de> MaybeOwned<'de> for &str {
  type Ty = &'de str;
}

impl<L, const N: usize> MaybeOwned<'_> for ArrayStr<L, N>
where
  L: LinearStorageLen,
{
  type Ty = Self;
}

impl<L, T, const N: usize> MaybeOwned<'_> for ArrayVector<L, T, N>
where
  L: LinearStorageLen,
{
  type Ty = Self;
}

impl<T, const N: usize> MaybeOwned<'_> for ArrayVectorCopy<T, N>
where
  T: Copy,
{
  type Ty = Self;
}

impl MaybeOwned<'_> for Box<str> {
  type Ty = Self;
}

impl<L> MaybeOwned<'_> for Str<L>
where
  L: LinearStorageLen,
{
  type Ty = Self;
}

impl MaybeOwned<'_> for String {
  type Ty = Self;
}

impl<T> MaybeOwned<'_> for Vec<T> {
  type Ty = Self;
}

impl<L, T> MaybeOwned<'_> for Vector<L, T>
where
  L: LinearStorageLen,
{
  type Ty = Self;
}
