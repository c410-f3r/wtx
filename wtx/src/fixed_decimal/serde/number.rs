//! Deserializes/Serializes a [`FixedDecimal`] from a number.
//!
//! Intended for easy-to-use and interoperability.

use crate::{
  collections::ArrayStrU8,
  fixed_decimal::{FixedDecimal, FixedDecimalStorage},
  num::NumLen,
};
use core::{
  fmt::{Formatter, Write as _},
  marker::PhantomData,
};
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
  const {
    assert!(T::NUM_LEN.is_b32() || T::NUM_LEN.is_b64());
  }
  match T::NUM_LEN {
    NumLen::B32 => serializer.serialize_f32(value.to_f32().unwrap_or_default()),
    NumLen::B8 | NumLen::B16 | NumLen::B64 | NumLen::B128 => {
      serializer.serialize_f64(value.to_f64().unwrap_or_default())
    }
  }
}

struct LocalVisitor<T, const N: usize>(PhantomData<T>);

impl<T, const N: usize> LocalVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn from_f64<E>(value: f64) -> Result<FixedDecimal<T, N>, E>
  where
    E: de::Error,
  {
    let mut buffer = ArrayStrU8::<32>::new();
    buffer.write_fmt(format_args!("{value}")).map_err(E::custom)?;
    FixedDecimal::try_from(buffer.as_bytes()).map_err(E::custom)
  }

  #[inline]
  fn from_integer_i64<E>(value: i64) -> Result<FixedDecimal<T, N>, E>
  where
    E: de::Error,
  {
    let fun = || FixedDecimal::from_integer(T::try_from(value).map_err(Into::into)?);
    fun().map_err(E::custom)
  }

  #[inline]
  fn from_integer_u64<E>(value: u64) -> Result<FixedDecimal<T, N>, E>
  where
    E: de::Error,
  {
    let fun = || FixedDecimal::from_integer(T::try_from(value).map_err(Into::into)?);
    fun().map_err(E::custom)
  }
}

impl<T, const N: usize> Visitor<'_> for LocalVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  type Value = FixedDecimal<T, N>;

  #[inline]
  fn expecting(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "a decimal with at most {N} fractional digits")
  }

  #[inline]
  fn visit_f32<E>(self, v: f32) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_f64(v.into())
  }

  #[inline]
  fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_f64(v)
  }

  #[inline]
  fn visit_i8<E>(self, v: i8) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i64(v.into())
  }

  #[inline]
  fn visit_i16<E>(self, v: i16) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i64(v.into())
  }

  #[inline]
  fn visit_i32<E>(self, v: i32) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i64(v.into())
  }

  #[inline]
  fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i64(v)
  }

  #[inline]
  fn visit_u8<E>(self, v: u8) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u64(v.into())
  }

  #[inline]
  fn visit_u16<E>(self, v: u16) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u64(v.into())
  }

  #[inline]
  fn visit_u32<E>(self, v: u32) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u64(v.into())
  }

  #[inline]
  fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u64(v)
  }
}
