//! Deserializes/Serializes a [`FixedDecimal`] from a string or a byte slice.
//!
//! Intended for exactness and interoperability.

use crate::fixed_decimal::{FixedDecimal, FixedDecimalStorage};
use alloc::vec::Vec;
use core::{fmt::Formatter, marker::PhantomData};
use serde::{
  Serializer,
  de::{self, Visitor},
};

/// See module documentation.
#[inline]
pub fn deserialize<'de, D, T, const N: usize>(
  deserializer: D,
) -> Result<FixedDecimal<T, N>, D::Error>
where
  D: serde::Deserializer<'de>,
  T: FixedDecimalStorage,
{
  deserializer.deserialize_any(LocalVisitor::<T, N>(PhantomData))
}

/// See module documentation.
#[inline]
pub fn serialize<S, T, const N: usize>(
  value: &FixedDecimal<T, N>,
  serializer: S,
) -> Result<S::Ok, S::Error>
where
  S: Serializer,
  T: FixedDecimalStorage,
{
  serializer.serialize_str(&value.nstr())
}

struct LocalVisitor<T, const N: usize>(PhantomData<T>);

impl<'de, T, const N: usize> Visitor<'de> for LocalVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  type Value = FixedDecimal<T, N>;

  #[inline]
  fn expecting(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "a decimal with at most {N} fractional digits")
  }

  #[inline]
  fn visit_borrowed_bytes<E>(self, v: &'de [u8]) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    FixedDecimal::try_from(v).map_err(E::custom)
  }

  #[inline]
  fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    self.visit_str(v)
  }

  #[inline]
  fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    self.visit_bytes(&v)
  }

  #[inline]
  fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    FixedDecimal::try_from(v).map_err(E::custom)
  }

  #[inline]
  fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    self.visit_bytes(v.as_bytes())
  }
}
