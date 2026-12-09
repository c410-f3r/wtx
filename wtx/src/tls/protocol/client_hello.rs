// https://datatracker.ietf.org/doc/html/rfc9846#section-4.1.2

use crate::{
  calendar::Datetime,
  codec::{Decode, Encode},
  collections::{ArrayVectorCopy, ArrayVectorU8, ShortBoxSliceU8, SingleTypeStorage, Vector},
  misc::{
    Lease,
    counter_writer::{CounterWriterBytesTy, u16_write},
  },
  tls::{
    AlertDescription, CipherSuite, MaxFragmentLength, NamedGroup, PublicKeys, TlsConfig, TlsError,
    misc::{decode_extension_ty, u8_chunk, u16_chunk},
    protocol::{
      alpn::Alpn, certificate_authorities::CertificateAuthorities, cookie::Cookie,
      extension::Extension, extension_ty::ExtensionTy, key_share_client_hello::KeyShareClientHello,
      key_share_entry::KeyShareEntry, named_group::NamedGroupAgreement,
      protocol_version::ProtocolVersion, protocol_versions::SupportedVersionsClient,
      psk_key_exchange_modes::PskKeyExchangeModes, server_name_list::ServerNameList,
      signature_algorithms::SignatureAlgorithms,
      signature_algorithms_cert::SignatureAlgorithmsCert, supported_groups::SupportedGroups,
    },
    tls_cc::TlsCc,
    tls_cc_wrappers::{TlsDecodeWrapper, TlsEncodeWrapper},
    tls_config::TlsConfigInner,
  },
  x509::CvPolicy,
};

#[derive(Debug)]
pub(crate) struct ClientHello<'any, G, TCG> {
  cookie: Option<Cookie<&'any [u8]>>,
  generic: G,
  legacy_session_id: ArrayVectorCopy<u8, 32>,
  random: [u8; 32],
  supported_versions: SupportedVersionsClient,
  tls_config: TCG,
}

impl<'any, G, TCG> ClientHello<'any, G, TCG> {
  pub(crate) const fn new(
    cookie: Option<Cookie<&'any [u8]>>,
    generic: G,
    legacy_session_id: ArrayVectorCopy<u8, 32>,
    random: [u8; 32],
    tls_config: TCG,
  ) -> Self {
    Self {
      cookie,
      generic,
      legacy_session_id,
      random,
      supported_versions: SupportedVersionsClient::new(ArrayVectorCopy::from_array([
        ProtocolVersion::Tls13,
      ])),
      tls_config,
    }
  }

  pub(crate) const fn generic(&self) -> &G {
    &self.generic
  }

  pub(crate) const fn legacy_session_id(&self) -> &ArrayVectorCopy<u8, 32> {
    &self.legacy_session_id
  }

  pub(crate) const fn random(&self) -> &[u8; 32] {
    &self.random
  }

  pub(crate) const fn supported_versions(&self) -> &SupportedVersionsClient {
    &self.supported_versions
  }

  pub(crate) const fn tls_config(&self) -> &TCG {
    &self.tls_config
  }
}

impl<'de> Decode<'de, TlsCc>
  for ClientHello<'de, KeyShareClientHello<&'de [u8]>, TlsConfigInner<&'de [u8], ()>>
{
  #[inline]
  fn decode(dw: &mut TlsDecodeWrapper<'de>) -> crate::Result<Self> {
    let err = TlsError::InvalidClientHelloLength;
    let _legacy_version = <[u8; 2] as Decode<'_, TlsCc>>::decode(dw)?;
    let random = <[u8; 32] as Decode<'de, TlsCc>>::decode(dw)?;
    let legacy_session_id = u8_chunk(dw, err, |el| Ok(el.bytes()))?.try_into().map_err(|_err| {
      crate::Error::TlsErrorReply(TlsError::InvalidLegacySessionId, AlertDescription::DecodeError)
    })?;
    let mut cipher_suites = ArrayVectorCopy::new();
    let mut extensions = Extensions::default();
    {
      let bytes = u16_chunk(dw, TlsError::InvalidCipherSuite, |el| Ok(el.bytes()))?;
      for [b0, b1] in bytes.as_chunks::<2>().0 {
        if let Ok(elem) = CipherSuite::try_from(u16::from_be_bytes([*b0, *b1])) {
          cipher_suites.push(elem)?;
        }
      }
    }
    let _legacy_compression_methods @ Ok([1, 0]) = <[u8; 2] as Decode<'de, TlsCc>>::decode(dw)
    else {
      return Err(crate::Error::TlsErrorReply(
        TlsError::InvalidLegacyCompressionMethods,
        AlertDescription::IllegalParameter,
      ));
    };
    u16_chunk(dw, err, |local_dw| {
      let mut seen_unknowns = ArrayVectorCopy::new();
      while !local_dw.bytes().is_empty() {
        let Some(extension_ty) = decode_extension_ty(local_dw, err, &mut seen_unknowns)? else {
          continue;
        };
        u16_chunk(local_dw, err, |local_local_dw| {
          manage_extension(local_local_dw, extension_ty, &mut extensions)
        })?;
      }
      Ok(())
    })?;
    let Some(supported_versions) = extensions.supported_versions else {
      return Err(TlsError::MissingSupportedVersions.into());
    };
    let Some(signature_algorithms) = extensions.signature_algorithms else {
      return Err(TlsError::MissingSignatureAlgorithms.into());
    };
    let Some(supported_groups) = extensions.supported_groups else {
      return Err(crate::Error::TlsErrorReply(
        TlsError::MissingSupportedGroups,
        AlertDescription::MissingExtension,
      ));
    };
    let Some(key_shares) = extensions.key_shares else {
      return Err(crate::Error::TlsErrorReply(
        TlsError::MissingKeyShares,
        AlertDescription::MissingExtension,
      ));
    };
    Ok(Self {
      cookie: None,
      generic: key_shares,
      legacy_session_id,
      random,
      supported_versions,
      tls_config: TlsConfigInner {
        alpn: extensions.alpn,
        cipher_suites,
        ctx: (),
        cv_policy: CvPolicy::new(Vector::new(), Datetime::default()),
        max_fragment_length: extensions.max_fragment_length,
        max_fragment_length_send: None,
        supported_groups,
        public_keys: PublicKeys::default(),
        server_name: extensions.server_name,
        signature_algorithms,
        signature_algorithms_cert: extensions.signature_algorithms_cert,
        trust_anchors: ShortBoxSliceU8::default(),
        unique_signature_algorithms: false,
      },
    })
  }
}

impl<TCG, TCX> Encode<TlsCc>
  for ClientHello<'_, &ArrayVectorU8<NamedGroupAgreement, { NamedGroup::len() }>, TCG>
where
  TCG: Lease<TlsConfig<TCX>> + SingleTypeStorage<Item = TCX>,
{
  #[inline]
  fn encode(&self, ew: &mut TlsEncodeWrapper<'_>) -> crate::Result<()> {
    let _ = ew.buffer().extend_from_copyable_slices([
      u16::from(ProtocolVersion::Tls12).to_be_bytes().as_slice(),
      &self.random[..],
      &[self.legacy_session_id.len()][..],
      &self.legacy_session_id,
      u16::from(self.tls_config.lease().inner.cipher_suites.len().wrapping_mul(2))
        .to_be_bytes()
        .as_slice(),
      {
        let mut cipher_suites = ArrayVectorCopy::<_, { 2 * CipherSuite::len() }>::new();
        for cipher_suite in &self.tls_config.lease().inner.cipher_suites {
          cipher_suites.extend_from_copyable_slice(&u16::from(*cipher_suite).to_be_bytes())?;
        }
        cipher_suites
      }
      .as_slice(),
      &[1, 0], //legacy_compression_methods,
    ])?;
    u16_write(CounterWriterBytesTy::IgnoresLen, None, ew, |local_ew| {
      if let Some(elem) = &self.tls_config.lease().inner.alpn {
        Extension::new(ExtensionTy::ApplicationLayerProtocolNegotiation, elem).encode(local_ew)?;
      }
      if let Some(cookie) = &self.cookie {
        Extension::new(ExtensionTy::Cookie, cookie).encode(local_ew)?;
      }
      {
        let mut client_shares = ArrayVectorU8::new();
        for secret in self.generic {
          client_shares.push(KeyShareEntry::new(secret.named_group(), secret.public_key()?))?;
        }
        Extension::new(ExtensionTy::KeyShare, KeyShareClientHello { client_shares })
          .encode(local_ew)?;
      }
      if let Some(max_fragment_length) = self.tls_config.lease().inner.max_fragment_length {
        Extension::new(ExtensionTy::MaxFragmentLength, max_fragment_length).encode(local_ew)?;
      }
      if let Some(name) = self.tls_config.lease().inner.server_name.as_ref() {
        Extension::new(ExtensionTy::ServerName, name).encode(local_ew)?;
      }
      Extension::new(
        ExtensionTy::SignatureAlgorithms,
        &self.tls_config.lease().inner.signature_algorithms,
      )
      .encode(local_ew)?;
      Extension::new(
        ExtensionTy::SignatureAlgorithmsCert,
        &self.tls_config.lease().inner.signature_algorithms_cert,
      )
      .encode(local_ew)?;
      Extension::new(ExtensionTy::SupportedGroups, &self.tls_config.lease().inner.supported_groups)
        .encode(local_ew)?;
      Extension::new(ExtensionTy::SupportedVersions, &self.supported_versions).encode(local_ew)?;
      Extension::new(ExtensionTy::PskKeyExchangeModes, PskKeyExchangeModes {}).encode(local_ew)?;
      crate::Result::Ok(())
    })?;
    Ok(())
  }
}

#[derive(Debug, Default)]
struct Extensions<'de> {
  alpn: Option<Alpn>,
  certificate_authorities: bool,
  client_certificate_type: bool,
  cookie: bool,
  early_data: bool,
  heartbeat: bool,
  key_shares: Option<KeyShareClientHello<&'de [u8]>>,
  max_fragment_length: Option<MaxFragmentLength>,
  padding: bool,
  post_handshake_auth: bool,
  pre_shared_key: bool,
  psk_key_exchange_modes: Option<PskKeyExchangeModes>,
  server_certificate_type: bool,
  server_name: Option<ServerNameList>,
  signature_algorithms_cert: Option<SignatureAlgorithmsCert>,
  signature_algorithms: Option<SignatureAlgorithms>,
  signed_certificate_timestamp: bool,
  status_request: bool,
  supported_groups: Option<SupportedGroups>,
  supported_versions: Option<SupportedVersionsClient>,
  use_srtp: bool,
}

fn decode_certificate_authorities<'de>(
  dw: &mut TlsDecodeWrapper<'de>,
  extensions: &mut Extensions<'de>,
) -> crate::Result<()> {
  duplicated_error(extensions.certificate_authorities)?;
  extensions.certificate_authorities = true;
  let certificate_authorities = CertificateAuthorities::<&[u8]>::decode(dw)?;
  if !dw.bytes().is_empty() {
    return Err(crate::Error::TlsErrorReply(
      TlsError::TrailingDataInExtension,
      AlertDescription::DecodeError,
    ));
  }
  if certificate_authorities.authorities.is_empty() {
    return Err(crate::Error::TlsErrorReply(
      TlsError::EmptyCertificateAuthorities,
      AlertDescription::DecodeError,
    ));
  }
  Ok(())
}

fn decode_key_share<'de>(
  dw: &mut TlsDecodeWrapper<'de>,
  extensions: &mut Extensions<'de>,
) -> crate::Result<()> {
  duplicated_error(extensions.key_shares.is_some())?;
  extensions.key_shares = Some(KeyShareClientHello::<&[u8]>::decode(dw)?);
  if !dw.bytes().is_empty() {
    return Err(TlsError::TrailingDataInExtension.into());
  }
  Ok(())
}

fn decode_server_name<'de>(
  dw: &mut TlsDecodeWrapper<'de>,
  extensions: &mut Extensions<'de>,
) -> crate::Result<()> {
  duplicated_error(extensions.server_name.is_some())?;
  extensions.server_name = Some(ServerNameList::decode(dw)?);
  if !dw.bytes().is_empty() {
    return Err(crate::Error::TlsErrorReply(
      TlsError::TrailingDataInExtension,
      AlertDescription::DecodeError,
    ));
  }
  Ok(())
}

const fn duplicated_error(is_some: bool) -> crate::Result<()> {
  if is_some {
    return Err(crate::Error::TlsErrorReply(
      TlsError::DuplicatedClientHelloParameters,
      AlertDescription::DecodeError,
    ));
  }
  Ok(())
}

#[inline]
fn manage_extension<'de>(
  dw: &mut TlsDecodeWrapper<'de>,
  extension_ty: ExtensionTy,
  extensions: &mut Extensions<'de>,
) -> crate::Result<()> {
  match extension_ty {
    ExtensionTy::ApplicationLayerProtocolNegotiation => {
      duplicated_error(extensions.alpn.is_some())?;
      extensions.alpn = Some(Alpn::decode(dw)?);
    }
    ExtensionTy::CertificateAuthorities => decode_certificate_authorities(dw, extensions)?,
    ExtensionTy::ClientCertificateType => set_flag_once(&mut extensions.client_certificate_type)?,
    ExtensionTy::Cookie => set_flag_once(&mut extensions.cookie)?,
    ExtensionTy::EarlyData => set_flag_once(&mut extensions.early_data)?,
    ExtensionTy::Heartbeat => set_flag_once(&mut extensions.heartbeat)?,
    ExtensionTy::MaxFragmentLength => {
      duplicated_error(extensions.max_fragment_length.is_some())?;
      extensions.max_fragment_length = Some(MaxFragmentLength::decode(dw)?);
    }
    ExtensionTy::Padding => set_flag_once(&mut extensions.padding)?,
    ExtensionTy::PostHandshakeAuth => set_flag_once(&mut extensions.post_handshake_auth)?,
    ExtensionTy::PreSharedKey => set_flag_once(&mut extensions.pre_shared_key)?,
    ExtensionTy::PskKeyExchangeModes => {
      duplicated_error(extensions.psk_key_exchange_modes.is_some())?;
      extensions.psk_key_exchange_modes = Some(PskKeyExchangeModes {});
    }
    ExtensionTy::KeyShare => decode_key_share(dw, extensions)?,
    ExtensionTy::ServerCertificateType => set_flag_once(&mut extensions.server_certificate_type)?,
    ExtensionTy::ServerName => decode_server_name(dw, extensions)?,
    ExtensionTy::SignedCertificateTimestamp => {
      set_flag_once(&mut extensions.signed_certificate_timestamp)?;
    }
    ExtensionTy::SignatureAlgorithms => {
      duplicated_error(extensions.signature_algorithms.is_some())?;
      extensions.signature_algorithms = Some(SignatureAlgorithms::decode(dw)?);
    }
    ExtensionTy::SignatureAlgorithmsCert => {
      duplicated_error(extensions.signature_algorithms_cert.is_some())?;
      extensions.signature_algorithms_cert = Some(SignatureAlgorithmsCert::decode(dw)?);
    }
    ExtensionTy::StatusRequest => set_flag_once(&mut extensions.status_request)?,
    ExtensionTy::SupportedGroups => {
      duplicated_error(extensions.supported_groups.is_some())?;
      extensions.supported_groups = Some(SupportedGroups::decode(dw)?);
    }
    ExtensionTy::SupportedVersions => {
      duplicated_error(extensions.supported_versions.is_some())?;
      extensions.supported_versions = Some(SupportedVersionsClient::decode(dw)?);
    }
    ExtensionTy::UseSrtp => set_flag_once(&mut extensions.use_srtp)?,
    ExtensionTy::OidFilters => {
      return Err(crate::Error::TlsErrorReply(
        TlsError::MismatchedExtension,
        AlertDescription::BadRecordMac,
      ));
    }
  }
  Ok(())
}

const fn set_flag_once(flag: &mut bool) -> crate::Result<()> {
  if *flag {
    return Err(crate::Error::TlsErrorReply(
      TlsError::DuplicatedClientHelloParameters,
      AlertDescription::DecodeError,
    ));
  }
  *flag = true;
  Ok(())
}
