#[allow(unused_imports, reason = "Depends on the selection of features")]
use alloc::boxed::Box;

#[cfg(feature = "crypto-ruco")]
impl From<aead::Error> for crate::Error {
  #[inline]
  #[track_caller]
  fn from(from: aead::Error) -> Self {
    Self::Aead(from)
  }
}

#[cfg(feature = "argon2")]
impl From<argon2::Error> for crate::Error {
  #[inline]
  #[track_caller]
  fn from(from: argon2::Error) -> Self {
    Self::Argon2(from)
  }
}

#[cfg(feature = "crypto-ruco")]
impl From<crypto_common::InvalidLength> for crate::Error {
  #[inline]
  #[track_caller]
  fn from(from: crypto_common::InvalidLength) -> Self {
    Self::CryptoCommonInvalidLength(from)
  }
}

#[cfg(feature = "crypto-ruco")]
impl From<crypto_common::InvalidKey> for crate::Error {
  #[inline]
  #[track_caller]
  fn from(from: crypto_common::InvalidKey) -> Self {
    Self::CryptoCommonInvalidKey(from)
  }
}

#[cfg(feature = "crypto-ruco")]
impl From<elliptic_curve::Error> for crate::Error {
  #[inline]
  fn from(from: elliptic_curve::Error) -> Self {
    Self::EllipticCurve(from)
  }
}

#[cfg(feature = "embassy-net")]
impl From<embassy_net::tcp::Error> for crate::Error {
  #[inline]
  fn from(from: embassy_net::tcp::Error) -> Self {
    Self::EmbassyNetTcp(from)
  }
}

#[cfg(feature = "embassy-net")]
impl From<embassy_net::udp::BindError> for crate::Error {
  #[inline]
  fn from(from: embassy_net::udp::BindError) -> Self {
    Self::EmbassyNetUdpBind(from)
  }
}

#[cfg(feature = "embassy-net")]
impl From<embassy_net::udp::RecvError> for crate::Error {
  #[inline]
  fn from(from: embassy_net::udp::RecvError) -> Self {
    Self::EmbassyNetUdpRecv(from)
  }
}

#[cfg(feature = "embassy-net")]
impl From<embassy_net::udp::SendError> for crate::Error {
  #[inline]
  fn from(from: embassy_net::udp::SendError) -> Self {
    Self::EmbassyNetUdpSend(from)
  }
}

#[cfg(feature = "getrandom")]
impl From<getrandom::Error> for crate::Error {
  #[inline]
  fn from(from: getrandom::Error) -> Self {
    Self::GetRandom(from)
  }
}

#[cfg(feature = "crypto-graviola")]
impl From<graviola::Error> for crate::Error {
  #[inline]
  fn from(from: graviola::Error) -> Self {
    Self::Graviola(from)
  }
}

#[cfg(feature = "httparse")]
impl From<httparse::Error> for crate::Error {
  #[inline]
  fn from(from: httparse::Error) -> Self {
    Self::HttpParse(from)
  }
}

#[cfg(feature = "crypto-ruco")]
impl From<digest::MacError> for crate::Error {
  #[inline]
  fn from(from: digest::MacError) -> Self {
    Self::Mac(from)
  }
}

#[cfg(feature = "crypto-ruco")]
impl From<pkcs1::Error> for crate::Error {
  #[inline]
  fn from(from: pkcs1::Error) -> Self {
    Self::Pkcs1(from.into())
  }
}

#[cfg(feature = "crypto-ruco")]
impl From<pkcs8::Error> for crate::Error {
  #[inline]
  fn from(from: pkcs8::Error) -> Self {
    Self::Pkcs8(from.into())
  }
}

#[cfg(feature = "quick-protobuf")]
impl From<quick_protobuf::Error> for crate::Error {
  #[inline]
  fn from(from: quick_protobuf::Error) -> Self {
    Self::QuickProtobuf(from.into())
  }
}

#[cfg(feature = "quick-xml")]
impl From<quick_xml::Error> for crate::Error {
  #[inline]
  fn from(from: quick_xml::Error) -> Self {
    Self::QuickXml(from.into())
  }
}

#[cfg(feature = "quick-xml")]
impl From<quick_xml::events::attributes::AttrError> for crate::Error {
  #[inline]
  fn from(from: quick_xml::events::attributes::AttrError) -> Self {
    Self::QuickXmlAttr(from.into())
  }
}

#[cfg(feature = "rust_decimal")]
impl From<rust_decimal::Error> for crate::Error {
  #[inline]
  fn from(from: rust_decimal::Error) -> Self {
    Self::RustDecimal(from.into())
  }
}

#[cfg(feature = "serde")]
impl From<::serde::de::value::Error> for crate::Error {
  #[inline]
  fn from(from: ::serde::de::value::Error) -> Self {
    Self::SerdeDeValue(from.into())
  }
}

#[cfg(feature = "serde_json")]
impl From<serde_json::Error> for crate::Error {
  #[inline]
  fn from(from: serde_json::Error) -> Self {
    Self::SerdeJson(from)
  }
}

#[cfg(feature = "crypto-ruco")]
impl From<signature::Error> for crate::Error {
  #[inline]
  fn from(from: signature::Error) -> Self {
    Self::Signature(from.into())
  }
}

#[cfg(feature = "crypto-ruco")]
impl From<spki::Error> for crate::Error {
  #[inline]
  fn from(from: spki::Error) -> Self {
    Self::Spki(from.into())
  }
}

#[cfg(feature = "tokio")]
impl From<tokio::task::JoinError> for crate::Error {
  #[inline]
  fn from(from: tokio::task::JoinError) -> Self {
    Self::TokioJoin(from.into())
  }
}

#[cfg(feature = "tracing-subscriber")]
impl From<tracing_subscriber::util::TryInitError> for crate::Error {
  #[inline]
  fn from(from: tracing_subscriber::util::TryInitError) -> Self {
    Self::TryInit(from.into())
  }
}

#[cfg(feature = "std")]
impl<T> From<std::sync::TryLockError<T>> for crate::Error {
  #[inline]
  fn from(from: std::sync::TryLockError<T>) -> Self {
    Self::TryLock(match from {
      std::sync::TryLockError::Poisoned(_) => {
        std::sync::TryLockError::Poisoned(std::sync::PoisonError::new(()))
      }
      std::sync::TryLockError::WouldBlock => std::sync::TryLockError::WouldBlock,
    })
  }
}

#[cfg(feature = "uuid")]
impl From<uuid::Error> for crate::Error {
  #[inline]
  fn from(value: uuid::Error) -> Self {
    Self::Uuid(value.into())
  }
}

#[cfg(feature = "zip")]
impl From<zip::result::ZipError> for crate::Error {
  #[inline]
  fn from(value: zip::result::ZipError) -> Self {
    Self::Zip(value.into())
  }
}

#[cfg(feature = "zlib-rs")]
impl From<zlib_rs::DeflateError> for crate::Error {
  #[inline]
  fn from(value: zlib_rs::DeflateError) -> Self {
    Self::ZlibRsDeflate(value)
  }
}

#[cfg(feature = "zlib-rs")]
impl From<zlib_rs::InflateError> for crate::Error {
  #[inline]
  fn from(value: zlib_rs::InflateError) -> Self {
    Self::ZlibRsInflate(value)
  }
}

#[cfg(feature = "serde")]
mod serde {
  use crate::error::oapque_string_err;
  use core::fmt::Display;

  impl serde::ser::Error for crate::Error {
    #[inline]
    fn custom<T>(msg: T) -> Self
    where
      T: Display,
    {
      Self::Generic(oapque_string_err(format_args!("{msg}")).try_into().unwrap_or_default())
    }
  }
}
