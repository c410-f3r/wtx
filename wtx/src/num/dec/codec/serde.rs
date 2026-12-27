use crate::num::{
  NumLen,
  dec::{Dec, DecMantissa, DecNum, DecStorage, DecStr},
};
use alloc::vec::Vec;
use core::{
  fmt::{Display, Formatter, Write as _},
  marker::PhantomData,
};
use serde::{
  Deserialize, Deserializer, Serialize, Serializer,
  de::{self, Visitor},
};

// DecMantissa

impl<'de, T, const N: usize> Deserialize<'de> for DecMantissa<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    const {
      let _: () = Dec::<T, N>::CHECK;
    }
    let visitor = MantissaVisitor::<T, N>(PhantomData);
    if T::IS_SIGNED {
      match T::NUM_LEN {
        NumLen::B8 => deserializer.deserialize_i8(visitor),
        NumLen::B16 => deserializer.deserialize_i16(visitor),
        NumLen::B32 => deserializer.deserialize_i32(visitor),
        NumLen::B64 => deserializer.deserialize_i64(visitor),
        NumLen::B128 | NumLen::B256 => deserializer.deserialize_i128(visitor),
      }
    } else {
      match T::NUM_LEN {
        NumLen::B8 => deserializer.deserialize_u8(visitor),
        NumLen::B16 => deserializer.deserialize_u16(visitor),
        NumLen::B32 => deserializer.deserialize_u32(visitor),
        NumLen::B64 => deserializer.deserialize_u64(visitor),
        NumLen::B128 | NumLen::B256 => deserializer.deserialize_u128(visitor),
      }
    }
  }
}

impl<T, const N: usize> Serialize for DecMantissa<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    let mantissa = self.0.mantissa();
    if T::IS_SIGNED {
      match T::NUM_LEN {
        NumLen::B8 => serializer.serialize_i8(mantissa.try_into().unwrap_or_default()),
        NumLen::B16 => serializer.serialize_i16(mantissa.try_into().unwrap_or_default()),
        NumLen::B32 => serializer.serialize_i32(mantissa.try_into().unwrap_or_default()),
        NumLen::B64 => serializer.serialize_i64(mantissa.try_into().unwrap_or_default()),
        NumLen::B128 | NumLen::B256 => {
          serializer.serialize_i128(mantissa.try_into().unwrap_or_default())
        }
      }
    } else {
      match T::NUM_LEN {
        NumLen::B8 => serializer.serialize_u8(mantissa.try_into().unwrap_or_default()),
        NumLen::B16 => serializer.serialize_u16(mantissa.try_into().unwrap_or_default()),
        NumLen::B32 => serializer.serialize_u32(mantissa.try_into().unwrap_or_default()),
        NumLen::B64 => serializer.serialize_u64(mantissa.try_into().unwrap_or_default()),
        NumLen::B128 | NumLen::B256 => {
          serializer.serialize_u128(mantissa.try_into().unwrap_or_default())
        }
      }
    }
  }
}

struct MantissaVisitor<T, const N: usize>(PhantomData<T>);

impl<T, const N: usize> MantissaVisitor<T, N>
where
  T: DecStorage,
{
  #[inline(always)]
  fn from_integer_i128<E>(value: i128) -> Result<DecMantissa<T, N>, E>
  where
    E: de::Error,
  {
    T::try_from(value)
      .map(|elem| DecMantissa::new(Dec::from_mantissa(elem)))
      .map_err(Into::into)
      .map_err(E::custom)
  }

  #[inline(always)]
  fn from_integer_u128<E>(value: u128) -> Result<DecMantissa<T, N>, E>
  where
    E: de::Error,
  {
    T::try_from(value)
      .map(|elem| DecMantissa::new(Dec::from_mantissa(elem)))
      .map_err(Into::into)
      .map_err(E::custom)
  }
}

impl<T, const N: usize> Visitor<'_> for MantissaVisitor<T, N>
where
  T: DecStorage,
{
  type Value = DecMantissa<T, N>;

  #[inline]
  fn expecting(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "a mantissa with at most {} digits", T::MAX_DIGITS)
  }

  #[inline]
  fn visit_i8<E>(self, v: i8) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v.into())
  }

  #[inline]
  fn visit_i16<E>(self, v: i16) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v.into())
  }

  #[inline]
  fn visit_i32<E>(self, v: i32) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v.into())
  }

  #[inline]
  fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v.into())
  }

  #[inline]
  fn visit_i128<E>(self, v: i128) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v)
  }

  #[inline]
  fn visit_u8<E>(self, v: u8) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v.into())
  }

  #[inline]
  fn visit_u16<E>(self, v: u16) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v.into())
  }

  #[inline]
  fn visit_u32<E>(self, v: u32) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v.into())
  }

  #[inline]
  fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v.into())
  }

  #[inline]
  fn visit_u128<E>(self, v: u128) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v)
  }
}

// DecNum

impl<'de, T, const N: usize> Deserialize<'de> for DecNum<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    const {
      let _: () = Dec::<T, N>::CHECK;
    }
    let visitor = NumVisitor::<T, N>(PhantomData);
    match T::NUM_LEN {
      NumLen::B8 | NumLen::B16 | NumLen::B32 => deserializer.deserialize_f32(visitor),
      NumLen::B64 | NumLen::B128 | NumLen::B256 => deserializer.deserialize_f64(visitor),
    }
  }
}

impl<T, const N: usize> Serialize for DecNum<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    match T::NUM_LEN {
      NumLen::B8 | NumLen::B16 | NumLen::B32 => {
        serializer.serialize_f32(self.0.try_into().unwrap_or_default())
      }
      NumLen::B64 | NumLen::B128 | NumLen::B256 => {
        serializer.serialize_f64(self.0.try_into().unwrap_or_default())
      }
    }
  }
}

struct NumVisitor<T, const N: usize>(PhantomData<T>);

impl<T, const N: usize> NumVisitor<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn from_display<E>(value: impl Display) -> Result<DecNum<T, N>, E>
  where
    E: de::Error,
  {
    let mut buffer = crate::collections::ArrayStrU8::<48>::new();
    buffer.write_fmt(format_args!("{value}")).map_err(E::custom)?;
    Dec::try_from(buffer.as_bytes()).map(DecNum::new).map_err(E::custom)
  }

  #[inline]
  fn from_integer_i128<E>(value: i128) -> Result<DecNum<T, N>, E>
  where
    E: de::Error,
  {
    Dec::try_from(value).map(DecNum::new).map_err(E::custom)
  }

  #[inline]
  fn from_integer_u128<E>(value: u128) -> Result<DecNum<T, N>, E>
  where
    E: de::Error,
  {
    Dec::try_from(value).map(DecNum::new).map_err(E::custom)
  }
}

impl<T, const N: usize> Visitor<'_> for NumVisitor<T, N>
where
  T: DecStorage,
{
  type Value = DecNum<T, N>;

  #[inline]
  fn expecting(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "a decimal with at most {N} fractional digits")
  }

  #[inline]
  fn visit_f32<E>(self, v: f32) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_display(v)
  }

  #[inline]
  fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_display(v)
  }

  #[inline]
  fn visit_i8<E>(self, v: i8) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v.into())
  }

  #[inline]
  fn visit_i16<E>(self, v: i16) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v.into())
  }

  #[inline]
  fn visit_i32<E>(self, v: i32) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v.into())
  }

  #[inline]
  fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v.into())
  }

  #[inline]
  fn visit_i128<E>(self, v: i128) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_i128(v)
  }

  #[inline]
  fn visit_u8<E>(self, v: u8) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v.into())
  }

  #[inline]
  fn visit_u16<E>(self, v: u16) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v.into())
  }

  #[inline]
  fn visit_u32<E>(self, v: u32) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v.into())
  }

  #[inline]
  fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v.into())
  }

  #[inline]
  fn visit_u128<E>(self, v: u128) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Self::from_integer_u128(v)
  }
}

// DecStr

impl<'de, T, const N: usize> Deserialize<'de> for DecStr<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    const { Dec::<T, N>::CHECK }
    deserializer.deserialize_str(StrVisitor::<T, N>(PhantomData))
  }
}

impl<T, const N: usize> Serialize for DecStr<T, N>
where
  T: DecStorage,
{
  #[inline]
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_str(&self.0.nstr())
  }
}

struct StrVisitor<T, const N: usize>(PhantomData<T>);

impl<'de, T, const N: usize> Visitor<'de> for StrVisitor<T, N>
where
  T: DecStorage,
{
  type Value = DecStr<T, N>;

  #[inline]
  fn expecting(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "a decimal with at most {N} fractional digits")
  }

  #[inline]
  fn visit_borrowed_bytes<E>(self, v: &'de [u8]) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    Dec::try_from(v).map(DecStr::new).map_err(E::custom)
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
    Dec::try_from(v).map(DecStr::new).map_err(E::custom)
  }

  #[inline]
  fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
  where
    E: de::Error,
  {
    self.visit_bytes(v.as_bytes())
  }
}

cfg_select! {
  feature = "dec-mantissa" => {
    impl<'de, T, const N: usize> Deserialize<'de> for Dec<T, N>
    where
      T: DecStorage,
    {
      #[inline]
      fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
      where
        D: Deserializer<'de>,
      {
        DecMantissa::<T, N>::deserialize(deserializer).map(DecMantissa::inner)
      }
    }

    impl<T, const N: usize> Serialize for Dec<T, N>
    where
      T: DecStorage,
    {
      #[inline]
      fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
      where
        S: Serializer,
      {
        DecMantissa::new(*self).serialize(serializer)
      }
    }
  }
  feature = "dec-num" => {
    impl<'de, T, const N: usize> Deserialize<'de> for Dec<T, N>
    where
      T: DecStorage,
    {
      #[inline]
      fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
      where
        D: Deserializer<'de>,
      {
        DecNum::<T, N>::deserialize(deserializer).map(DecNum::inner)
      }
    }

    impl<T, const N: usize> Serialize for Dec<T, N>
    where
      T: DecStorage,
    {
      #[inline]
      fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
      where
        S: Serializer,
      {
        DecNum::new(*self).serialize(serializer)
      }
    }
  }
  feature = "dec-str" => {
    impl<'de, T, const N: usize> Deserialize<'de> for Dec<T, N>
    where
      T: DecStorage,
    {
      #[inline]
      fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
      where
        D: Deserializer<'de>,
      {
        DecStr::<T, N>::deserialize(deserializer).map(DecStr::inner)
      }
    }

    impl<T, const N: usize> Serialize for Dec<T, N>
    where
      T: DecStorage,
    {
      #[inline]
      fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
      where
        S: Serializer,
      {
        DecStr::new(*self).serialize(serializer)
      }
    }
  }
  _ => {}
}

#[cfg(test)]
mod tests {
  use crate::num::dec::{Ud64_9_Num, Ud128_0_Num};

  #[test]
  fn deserializes_large_numbers() {
    let value: u128 = "100000000000000000000000000000000".parse().unwrap();
    let num: Ud128_0_Num = serde_json::from_str("100000000000000000000000000000000").unwrap();
    assert_eq!(num.mantissa(), value);
    let num: Ud128_0_Num = serde_json::from_str("18446744073709551615").unwrap();
    assert_eq!(num.mantissa(), u128::from(u64::MAX));
  }

  #[test]
  fn ignores_missing_fields() {
    #[derive(Debug, serde::Deserialize)]
    struct Foo {
      bar: Option<Ud64_9_Num>,
    }

    let _bar = serde_json::from_str::<Foo>("{}").unwrap().bar;
  }
}
