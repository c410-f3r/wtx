use crate::{
  fixed_decimal::{
    FixedDecimal, FixedDecimalMantissa, FixedDecimalNum, FixedDecimalStorage, FixedDecimalStr,
  },
  num::NumLen,
};
use alloc::vec::Vec;
use core::fmt::{Formatter, Write as _};
use serde::{
  Deserialize, Deserializer, Serialize, Serializer,
  de::{self, Visitor},
};

// FixedDecimalCodecMantissa

impl<'de, T, const N: usize> Deserialize<'de> for FixedDecimalMantissa<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    const {
      let _: () = FixedDecimal::<T, N>::CHECK;
      assert!(!T::NUM_LEN.is_b128());
    }
    let visitor = MantissaVisitor::<T, N>(core::marker::PhantomData);
    if T::IS_SIGNED {
      match T::NUM_LEN {
        NumLen::B8 => deserializer.deserialize_i8(visitor),
        NumLen::B16 => deserializer.deserialize_i16(visitor),
        NumLen::B32 => deserializer.deserialize_i32(visitor),
        NumLen::B64 | NumLen::B128 => deserializer.deserialize_i64(visitor),
      }
    } else {
      match T::NUM_LEN {
        NumLen::B8 => deserializer.deserialize_u8(visitor),
        NumLen::B16 => deserializer.deserialize_u16(visitor),
        NumLen::B32 => deserializer.deserialize_u32(visitor),
        NumLen::B64 | NumLen::B128 => deserializer.deserialize_u64(visitor),
      }
    }
  }
}

impl<T, const N: usize> Serialize for FixedDecimalMantissa<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    const {
      assert!(!T::NUM_LEN.is_b128());
    }
    let mantissa = self.0.mantissa();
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
}

struct MantissaVisitor<T, const N: usize>(core::marker::PhantomData<T>);

impl<T, const N: usize> MantissaVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn from_integer_i64<E>(value: i64) -> Result<FixedDecimalMantissa<T, N>, E>
  where
    E: de::Error,
  {
    T::try_from(value)
      .map(|elem| FixedDecimalMantissa::new(FixedDecimal::from_mantissa(elem)))
      .map_err(Into::into)
      .map_err(E::custom)
  }

  #[inline]
  fn from_integer_u64<E>(value: u64) -> Result<FixedDecimalMantissa<T, N>, E>
  where
    E: de::Error,
  {
    T::try_from(value)
      .map(|elem| FixedDecimalMantissa::new(FixedDecimal::from_mantissa(elem)))
      .map_err(Into::into)
      .map_err(E::custom)
  }
}

impl<T, const N: usize> Visitor<'_> for MantissaVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  type Value = FixedDecimalMantissa<T, N>;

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

// FixedDecimalCodecNum

impl<'de, T, const N: usize> Deserialize<'de> for FixedDecimalNum<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    const {
      let _: () = FixedDecimal::<T, N>::CHECK;
      assert!(T::NUM_LEN.is_b32() || T::NUM_LEN.is_b64());
    }
    let visitor = NumVisitor::<T, N>(core::marker::PhantomData);
    match T::NUM_LEN {
      NumLen::B32 => deserializer.deserialize_f32(visitor),
      NumLen::B8 | NumLen::B16 | NumLen::B64 | NumLen::B128 => {
        deserializer.deserialize_f64(visitor)
      }
    }
  }
}

impl<T, const N: usize> Serialize for FixedDecimalNum<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    const {
      assert!(T::NUM_LEN.is_b32() || T::NUM_LEN.is_b64());
    }
    match T::NUM_LEN {
      NumLen::B32 => serializer.serialize_f32(self.0.to_f32().unwrap_or_default()),
      NumLen::B8 | NumLen::B16 | NumLen::B64 | NumLen::B128 => {
        serializer.serialize_f64(self.0.to_f64().unwrap_or_default())
      }
    }
  }
}

struct NumVisitor<T, const N: usize>(core::marker::PhantomData<T>);

impl<T, const N: usize> NumVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn from_f64<E>(value: f64) -> Result<FixedDecimalNum<T, N>, E>
  where
    E: de::Error,
  {
    let mut buffer = crate::collections::ArrayStrU8::<32>::new();
    buffer.write_fmt(format_args!("{value}")).map_err(E::custom)?;
    FixedDecimal::try_from(buffer.as_bytes()).map(FixedDecimalNum::new).map_err(E::custom)
  }

  #[inline]
  fn from_integer_i64<E>(value: i64) -> Result<FixedDecimalNum<T, N>, E>
  where
    E: de::Error,
  {
    let fun = || FixedDecimal::from_integer(T::try_from(value).map_err(Into::into)?);
    fun().map(FixedDecimalNum::new).map_err(E::custom)
  }

  #[inline]
  fn from_integer_u64<E>(value: u64) -> Result<FixedDecimalNum<T, N>, E>
  where
    E: de::Error,
  {
    let fun = || FixedDecimal::from_integer(T::try_from(value).map_err(Into::into)?);
    fun().map(FixedDecimalNum::new).map_err(E::custom)
  }
}

impl<T, const N: usize> Visitor<'_> for NumVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  type Value = FixedDecimalNum<T, N>;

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

// FixedDecimalCodecStr

impl<'de, T, const N: usize> Deserialize<'de> for FixedDecimalStr<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    const { FixedDecimal::<T, N>::CHECK }
    deserializer.deserialize_str(StrVisitor::<T, N>(core::marker::PhantomData))
  }
}

impl<T, const N: usize> Serialize for FixedDecimalStr<T, N>
where
  T: FixedDecimalStorage,
{
  #[inline]
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_str(&self.0.nstr())
  }
}

struct StrVisitor<T, const N: usize>(core::marker::PhantomData<T>);

impl<'de, T, const N: usize> Visitor<'de> for StrVisitor<T, N>
where
  T: FixedDecimalStorage,
{
  type Value = FixedDecimalStr<T, N>;

  #[inline]
  fn expecting(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "a decimal with at most {N} fractional digits")
  }

  #[inline]
  fn visit_borrowed_bytes<E>(self, v: &'de [u8]) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    FixedDecimal::try_from(v).map(FixedDecimalStr::new).map_err(E::custom)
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
    FixedDecimal::try_from(v).map(FixedDecimalStr::new).map_err(E::custom)
  }

  #[inline]
  fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    self.visit_bytes(v.as_bytes())
  }
}

#[cfg(test)]
mod tests {
  use crate::fixed_decimal::Ud64_8_Num;

  #[test]
  fn ignores_missing_fields() {
    #[derive(Debug, serde::Deserialize)]
    struct Foo {
      bar: Option<Ud64_8_Num>,
    }

    let _bar = serde_json::from_str::<Foo>("{}").unwrap().bar;
  }
}
