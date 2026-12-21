//! Deserializes/Serializes a [`FixedDecimal`] using the mantissa. For example, a `1234` mantissa
//! is a `12.34` number when `N = 2`.
//!
//! Intended for exactness and performance when both ends understand the protocol.

use crate::{
  fixed_decimal::{FixedDecimal, FixedDecimalStorage},
  num::NumLen,
};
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
  const {
    assert!(!T::NUM_LEN.is_b128());
  }
  let mantissa = value.mantissa();
  if T::IS_SIGNED {
    match T::NUM_LEN {
      NumLen::B8 => serializer.serialize_i8(mantissa.try_into().unwrap_or_default()),
      NumLen::B16 => serializer.serialize_i16(mantissa.try_into().unwrap_or_default()),
      NumLen::B32 => serializer.serialize_i32(mantissa.try_into().unwrap_or_default()),
      NumLen::B64 | NumLen::B128 => {
        serializer.serialize_i64(mantissa.try_into().unwrap_or_default())
      }
    }
  } else {
    match T::NUM_LEN {
      NumLen::B8 => serializer.serialize_u8(mantissa.try_into().unwrap_or_default()),
      NumLen::B16 => serializer.serialize_u16(mantissa.try_into().unwrap_or_default()),
      NumLen::B32 => serializer.serialize_u32(mantissa.try_into().unwrap_or_default()),
      NumLen::B64 | NumLen::B128 => {
        serializer.serialize_u64(mantissa.try_into().unwrap_or_default())
      }
    }
  }
}

struct LocalVisitor<T, const N: usize>(PhantomData<T>);

impl<T, const N: usize> LocalVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn from_integer_i64<E>(value: i64) -> Result<FixedDecimal<T, N>, E>
  where
    E: de::Error,
  {
    T::try_from(value).map(FixedDecimal::from_mantissa).map_err(Into::into).map_err(E::custom)
  }

  #[inline]
  fn from_integer_u64<E>(value: u64) -> Result<FixedDecimal<T, N>, E>
  where
    E: de::Error,
  {
    T::try_from(value).map(FixedDecimal::from_mantissa).map_err(Into::into).map_err(E::custom)
  }
}

impl<T, const N: usize> Visitor<'_> for LocalVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  type Value = FixedDecimal<T, N>;

  #[inline]
  fn expecting(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "a mantissa with at most {} digits", T::MAX_DIGITS)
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
