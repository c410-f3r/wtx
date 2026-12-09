// https://datatracker.ietf.org/doc/html/rfc9846#section-4.1.3

use crate::{
  codec::{Decode, Encode},
  collections::ArrayVectorCopy,
  misc::counter_writer::{CounterWriterBytesTy, u16_write},
  rng::CryptoRng,
  tls::{
    AlertDescription, CipherSuite, HELLO_RETRY_REQUEST, TlsError,
    misc::{decode_extension_ty, u8_chunk, u16_chunk},
    protocol::{
      cookie::Cookie, extension::Extension, extension_ty::ExtensionTy,
      key_share_entry::KeyShareEntry, protocol_version::ProtocolVersion,
      protocol_versions::SupportedVersionsServer,
    },
    tls_cc::TlsCc,
    tls_cc_wrappers::{TlsDecodeWrapper, TlsEncodeWrapper},
  },
};

#[derive(Debug)]
pub(crate) struct ServerHello<'any> {
  cipher_suite: CipherSuite,
  cookie: Option<Cookie<&'any [u8]>>,
  is_hello_retry_request: bool,
  key_share: Option<KeyShareEntry<&'any [u8]>>,
  legacy_session_id_echo: ArrayVectorCopy<u8, 32>,
  legacy_version: ProtocolVersion,
  random: [u8; 32],
  supported_versions: SupportedVersionsServer,
}

impl<'any> ServerHello<'any> {
  pub(crate) fn new<RNG>(
    cipher_suite: CipherSuite,
    is_hello_retry_request: bool,
    key_share: Option<KeyShareEntry<&'any [u8]>>,
    legacy_session_id_echo: ArrayVectorCopy<u8, 32>,
    rng: &mut RNG,
  ) -> Self
  where
    RNG: CryptoRng,
  {
    let random = if is_hello_retry_request {
      HELLO_RETRY_REQUEST
    } else {
      let mut random = [0u8; 32];
      rng.fill_slice(&mut random);
      random
    };
    Self {
      cipher_suite,
      cookie: None,
      is_hello_retry_request,
      key_share,
      legacy_session_id_echo,
      legacy_version: ProtocolVersion::Tls12,
      random,
      supported_versions: SupportedVersionsServer::new(ProtocolVersion::Tls13),
    }
  }

  pub(crate) const fn cipher_suite(&self) -> CipherSuite {
    self.cipher_suite
  }

  pub(crate) const fn cookie(&self) -> Option<&Cookie<&'any [u8]>> {
    self.cookie.as_ref()
  }

  pub(crate) const fn is_hello_retry_request(&self) -> bool {
    self.is_hello_retry_request
  }

  pub(crate) const fn key_share(&self) -> Option<&KeyShareEntry<&'any [u8]>> {
    self.key_share.as_ref()
  }

  pub(crate) const fn legacy_session_id_echo(&self) -> &ArrayVectorCopy<u8, 32> {
    &self.legacy_session_id_echo
  }
}

impl<'de> Decode<'de, TlsCc> for ServerHello<'de> {
  #[inline]
  fn decode(dw: &mut TlsDecodeWrapper<'de>) -> crate::Result<Self> {
    let err = TlsError::InvalidServerHello;
    let legacy_version =
      ProtocolVersion::decode(dw).map_err(|_err| TlsError::InvalidServerHello)?;
    let random = <[u8; 32] as Decode<'de, TlsCc>>::decode(dw)?;
    let is_hello_retry_request = random == HELLO_RETRY_REQUEST;
    if is_hello_retry_request && !dw.is_first_server_hello() {
      return Err(crate::Error::TlsErrorReply(
        TlsError::HelloRetryRequestReceivedTwice,
        AlertDescription::UnexpectedMessage,
      ));
    }
    let legacy_session_id_echo = u8_chunk(dw, err, |el| Ok(el.bytes()))?.try_into()?;
    let cipher_suite = CipherSuite::decode(dw)?;
    let Ok(0) = <u8 as Decode<'de, TlsCc>>::decode(dw) else {
      return Err(crate::Error::TlsErrorReply(
        TlsError::InvalidLegacyCompressionMethod,
        AlertDescription::DecodeError,
      ));
    };
    let mut cookie_opt = None;
    let mut key_share_opt = None;
    let mut supported_versions_opt = None;
    u16_chunk(dw, err, |local_dw| {
      let mut seen_unknowns = ArrayVectorCopy::new();
      while !local_dw.bytes().is_empty() {
        let Some(extension_ty) = decode_extension_ty(local_dw, err, &mut seen_unknowns)? else {
          continue;
        };
        u16_chunk(local_dw, err, |local_local_dw| {
          manage_extension(
            local_local_dw,
            extension_ty,
            is_hello_retry_request,
            &mut cookie_opt,
            &mut key_share_opt,
            &mut supported_versions_opt,
          )
        })?;
      }
      if is_hello_retry_request && !seen_unknowns.is_empty() {
        return Err(crate::Error::TlsErrorReply(
          TlsError::MismatchedExtension,
          AlertDescription::UnsupportedExtension,
        ));
      }
      Ok(())
    })?;
    let Some(supported_versions) = supported_versions_opt else {
      return Err(version_error(dw, TlsError::MissingSupportedVersions));
    };
    if supported_versions.selected_version != ProtocolVersion::Tls13 {
      return Err(version_error(
        dw,
        TlsError::UnsupportedTlsVersion(Some(supported_versions.selected_version)),
      ));
    }
    if is_hello_retry_request {
      if key_share_opt.is_none() && cookie_opt.is_none() {
        return Err(crate::Error::TlsErrorReply(
          TlsError::EmptyHelloRetryRequest,
          AlertDescription::IllegalParameter,
        ));
      }
    } else if key_share_opt.is_none() {
      return Err(crate::Error::TlsErrorReply(
        TlsError::MissingKeyShares,
        AlertDescription::MissingExtension,
      ));
    }
    Ok(Self {
      cipher_suite,
      cookie: cookie_opt,
      is_hello_retry_request,
      key_share: key_share_opt,
      legacy_session_id_echo,
      legacy_version,
      random,
      supported_versions,
    })
  }
}

impl Encode<TlsCc> for ServerHello<'_> {
  #[inline]
  fn encode(&self, ew: &mut TlsEncodeWrapper<'_>) -> crate::Result<()> {
    self.legacy_version.encode(ew)?;
    let _ = ew.buffer().extend_from_copyable_slices([
      &self.random,
      &[self.legacy_session_id_echo.len()][..],
      &self.legacy_session_id_echo,
    ])?;
    self.cipher_suite.encode(ew)?;
    ew.buffer().push(0)?;
    u16_write(CounterWriterBytesTy::IgnoresLen, None, ew, |local_ew| {
      if let Some(cookie) = &self.cookie {
        Extension::new(ExtensionTy::Cookie, cookie).encode(local_ew)?;
      }
      if let Some(key_share) = &self.key_share {
        *local_ew.is_hello_retry_request_mut() = self.is_hello_retry_request;
        let rslt = Extension::new(ExtensionTy::KeyShare, key_share).encode(local_ew);
        *local_ew.is_hello_retry_request_mut() = false;
        rslt?;
      }
      Extension::new(ExtensionTy::SupportedVersions, &self.supported_versions).encode(local_ew)?;
      Ok(())
    })
  }
}

#[inline]
fn manage_extension<'de>(
  dw: &mut TlsDecodeWrapper<'de>,
  extension_ty: ExtensionTy,
  is_hello_retry_request: bool,
  cookie_opt: &mut Option<Cookie<&'de [u8]>>,
  key_share_opt: &mut Option<KeyShareEntry<&'de [u8]>>,
  supported_versions_opt: &mut Option<SupportedVersionsServer>,
) -> crate::Result<()> {
  match extension_ty {
    ExtensionTy::Cookie => {
      if !is_hello_retry_request {
        return Err(crate::Error::TlsErrorReply(
          TlsError::MismatchedExtension,
          AlertDescription::UnsupportedExtension,
        ));
      }
      if cookie_opt.is_some() {
        return Err(crate::Error::TlsErrorReply(
          TlsError::DuplicatedServerHelloParameters,
          AlertDescription::IllegalParameter,
        ));
      }
      *cookie_opt = Some(Cookie::decode(dw)?);
    }
    ExtensionTy::KeyShare => {
      if key_share_opt.is_some() {
        return Err(crate::Error::TlsErrorReply(
          TlsError::DuplicatedServerHelloParameters,
          AlertDescription::IllegalParameter,
        ));
      }
      *dw.is_hello_retry_request_mut() = is_hello_retry_request;
      let rslt = KeyShareEntry::decode(dw);
      *dw.is_hello_retry_request_mut() = false;
      *key_share_opt = Some(rslt?);
    }
    ExtensionTy::PreSharedKey => {
      if is_hello_retry_request {
        return Err(crate::Error::TlsErrorReply(
          TlsError::MismatchedExtension,
          AlertDescription::UnsupportedExtension,
        ));
      }
    }
    ExtensionTy::SupportedVersions => {
      if supported_versions_opt.is_some() {
        return Err(crate::Error::TlsErrorReply(
          TlsError::DuplicatedServerHelloParameters,
          AlertDescription::IllegalParameter,
        ));
      }
      *supported_versions_opt = Some(
        SupportedVersionsServer::decode(dw)
          .map_err(|_err| version_error(dw, TlsError::UnknownProtocolVersion))?,
      );
    }
    ExtensionTy::ApplicationLayerProtocolNegotiation
    | ExtensionTy::CertificateAuthorities
    | ExtensionTy::ClientCertificateType
    | ExtensionTy::EarlyData
    | ExtensionTy::Heartbeat
    | ExtensionTy::MaxFragmentLength
    | ExtensionTy::OidFilters
    | ExtensionTy::Padding
    | ExtensionTy::PostHandshakeAuth
    | ExtensionTy::PskKeyExchangeModes
    | ExtensionTy::ServerCertificateType
    | ExtensionTy::ServerName
    | ExtensionTy::SignatureAlgorithms
    | ExtensionTy::SignatureAlgorithmsCert
    | ExtensionTy::SignedCertificateTimestamp
    | ExtensionTy::StatusRequest
    | ExtensionTy::SupportedGroups
    | ExtensionTy::UseSrtp => {
      return Err(crate::Error::TlsErrorReply(
        TlsError::MismatchedExtension,
        AlertDescription::BadRecordMac,
      ));
    }
  }
  Ok(())
}

#[inline]
fn version_error(dw: &TlsDecodeWrapper<'_>, first_server_hello_err: TlsError) -> crate::Error {
  if dw.is_first_server_hello() {
    first_server_hello_err.into()
  } else {
    TlsError::SecondServerHelloVersionMismatch.into()
  }
}
