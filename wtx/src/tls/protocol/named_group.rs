use crate::{
  codec::{Decode, Encode},
  crypto::{
    Agreement, EcdhP256Global, EcdhP384Global, EcdhP521Global, P256MlKem768Global, X25519Global,
    X25519MlKem768Global,
  },
  misc::Lease,
  rng::CryptoRng,
  tls::{
    AlertDescription, TlsError,
    tls_cc::TlsCc,
    tls_cc_wrappers::{TlsDecodeWrapper, TlsEncodeWrapper},
  },
};

pub(crate) type NamedGroupAgreement = NamedGroupParam<
  EcdhP256Global,
  EcdhP384Global,
  EcdhP521Global,
  X25519Global,
  P256MlKem768Global,
  X25519MlKem768Global,
>;
pub(crate) type NamedGroupPk = NamedGroupParam<
  <EcdhP256Global as Agreement>::PublicKey,
  <EcdhP384Global as Agreement>::PublicKey,
  <EcdhP521Global as Agreement>::PublicKey,
  <X25519Global as Agreement>::PublicKey,
  <P256MlKem768Global as Agreement>::PublicKey,
  <X25519MlKem768Global as Agreement>::PublicKey,
>;
pub(crate) type NamedGroupSs = NamedGroupParam<
  <EcdhP256Global as Agreement>::SharedSecret,
  <EcdhP384Global as Agreement>::SharedSecret,
  <EcdhP521Global as Agreement>::SharedSecret,
  <X25519Global as Agreement>::SharedSecret,
  <P256MlKem768Global as Agreement>::SharedSecret,
  <X25519MlKem768Global as Agreement>::SharedSecret,
>;

/// Specifies the group or curve used for key exchange mechanisms.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NamedGroup {
  /// Secp256r1
  Secp256r1 = 23,
  /// Secp384r1
  #[default]
  Secp384r1 = 24,
  /// Secp521r1
  Secp521r1 = 25,
  /// X25519
  X25519 = 29,
  /// Secp256r1 and ML-KEM-768
  Secp256r1MlKem768 = 4587,
  /// X25519 and ML-KEM-768
  X25519MlKem768 = 4588,
}

impl NamedGroup {
  pub(crate) const PRIORITY: [Self; Self::len()] = [
    // CH picks the first traditional and the first PQ
    Self::X25519,
    Self::X25519MlKem768,
    // Everything else doesn't matter much for CH. It is more-or-less like a guidance for
    // custom selections.
    Self::Secp256r1MlKem768,
    Self::Secp384r1,
    Self::Secp521r1,
    // NSA is deprecating 256bit ECC. `X25519` is currently in first because of compatibility.
    Self::Secp256r1,
  ];

  pub(crate) fn agreement<RNG>(self, rng: &mut RNG) -> crate::Result<NamedGroupAgreement>
  where
    RNG: CryptoRng,
  {
    Ok(match self {
      NamedGroup::Secp256r1 => NamedGroupParam::Secp256r1(EcdhP256Global::generate(rng)?),
      NamedGroup::Secp384r1 => NamedGroupParam::Secp384r1(EcdhP384Global::generate(rng)?),
      NamedGroup::Secp521r1 => NamedGroupParam::Secp521r1(EcdhP521Global::generate(rng)?),
      NamedGroup::X25519 => NamedGroupParam::X25519(X25519Global::generate(rng)?),
      NamedGroup::X25519MlKem768 => {
        NamedGroupParam::X25519MlKem768(X25519MlKem768Global::generate(rng)?)
      }
      NamedGroup::Secp256r1MlKem768 => {
        NamedGroupParam::Secp256r1MlKem768(P256MlKem768Global::generate(rng)?)
      }
    })
  }

  pub(crate) const fn is_post_quantum(self) -> bool {
    matches!(self, Self::Secp256r1MlKem768 | Self::X25519MlKem768)
  }

  pub(crate) const fn len() -> usize {
    6
  }
}

impl<'de> Decode<'de, TlsCc> for NamedGroup {
  #[inline]
  fn decode(dw: &mut TlsDecodeWrapper<'de>) -> crate::Result<Self> {
    Self::try_from(<u16 as Decode<TlsCc>>::decode(dw)?)
  }
}

impl Encode<TlsCc> for NamedGroup {
  #[inline]
  fn encode(&self, ew: &mut TlsEncodeWrapper<'_>) -> crate::Result<()> {
    ew.buffer().extend_from_copyable_slice(&u16::from(*self).to_be_bytes())?;
    Ok(())
  }
}

impl From<NamedGroup> for u16 {
  #[inline]
  fn from(value: NamedGroup) -> Self {
    match value {
      NamedGroup::Secp256r1 => 23,
      NamedGroup::Secp384r1 => 24,
      NamedGroup::Secp521r1 => 25,
      NamedGroup::X25519 => 29,
      NamedGroup::Secp256r1MlKem768 => 4587,
      NamedGroup::X25519MlKem768 => 4588,
    }
  }
}

impl TryFrom<u16> for NamedGroup {
  type Error = crate::Error;
  #[inline]
  fn try_from(value: u16) -> crate::Result<Self> {
    Ok(match value {
      23 => NamedGroup::Secp256r1,
      24 => NamedGroup::Secp384r1,
      25 => NamedGroup::Secp521r1,
      29 => NamedGroup::X25519,
      4587 => NamedGroup::Secp256r1MlKem768,
      4588 => NamedGroup::X25519MlKem768,
      _ => return Err(TlsError::UnknownNamedGroup.into()),
    })
  }
}

impl NamedGroupAgreement {
  pub(crate) fn diffie_hellman(self, other_participant_pk: &[u8]) -> crate::Result<NamedGroupSs> {
    Ok(match self {
      NamedGroupParam::Secp256r1(elem) => NamedGroupParam::Secp256r1(
        elem.diffie_hellman(other_participant_pk).map_err(|err| tls_err(err, true))?,
      ),
      NamedGroupParam::Secp384r1(elem) => NamedGroupParam::Secp384r1(
        elem.diffie_hellman(other_participant_pk).map_err(|err| tls_err(err, true))?,
      ),
      NamedGroupParam::Secp521r1(elem) => NamedGroupParam::Secp521r1(
        elem.diffie_hellman(other_participant_pk).map_err(|err| tls_err(err, true))?,
      ),
      NamedGroupParam::X25519(elem) => NamedGroupParam::X25519(
        elem.diffie_hellman(other_participant_pk).map_err(|err| tls_err(err, true))?,
      ),
      NamedGroupParam::Secp256r1MlKem768(elem) => NamedGroupParam::Secp256r1MlKem768(
        elem.diffie_hellman(other_participant_pk).map_err(|err| tls_err(err, true))?,
      ),
      NamedGroupParam::X25519MlKem768(elem) => NamedGroupParam::X25519MlKem768(
        elem.diffie_hellman(other_participant_pk).map_err(|err| tls_err(err, true))?,
      ),
    })
  }

  pub(crate) fn public_key(&self) -> crate::Result<NamedGroupPk> {
    Ok(match self {
      NamedGroupParam::Secp256r1(elem) => NamedGroupParam::Secp256r1(elem.public_key()?),
      NamedGroupParam::Secp384r1(elem) => NamedGroupParam::Secp384r1(elem.public_key()?),
      NamedGroupParam::Secp521r1(elem) => NamedGroupParam::Secp521r1(elem.public_key()?),
      NamedGroupParam::X25519(elem) => NamedGroupParam::X25519(elem.public_key()?),
      NamedGroupParam::Secp256r1MlKem768(elem) => {
        NamedGroupParam::Secp256r1MlKem768(elem.public_key()?)
      }
      NamedGroupParam::X25519MlKem768(elem) => NamedGroupParam::X25519MlKem768(elem.public_key()?),
    })
  }

  pub(crate) fn server_exchange<RNG>(
    self,
    client_share: &[u8],
    rng: &mut RNG,
  ) -> crate::Result<(NamedGroupPk, NamedGroupSs)>
  where
    RNG: CryptoRng,
  {
    Ok(match self {
      NamedGroupParam::Secp256r1(elem) => {
        let (pk, ss) =
          elem.server_exchange(client_share, rng).map_err(|err| tls_err(err, false))?;
        (NamedGroupParam::Secp256r1(pk), NamedGroupParam::Secp256r1(ss))
      }
      NamedGroupParam::Secp384r1(elem) => {
        let (pk, ss) =
          elem.server_exchange(client_share, rng).map_err(|err| tls_err(err, false))?;
        (NamedGroupParam::Secp384r1(pk), NamedGroupParam::Secp384r1(ss))
      }
      NamedGroupParam::Secp521r1(elem) => {
        let (pk, ss) =
          elem.server_exchange(client_share, rng).map_err(|err| tls_err(err, false))?;
        (NamedGroupParam::Secp521r1(pk), NamedGroupParam::Secp521r1(ss))
      }
      NamedGroupParam::X25519(elem) => {
        let (pk, ss) =
          elem.server_exchange(client_share, rng).map_err(|err| tls_err(err, false))?;
        (NamedGroupParam::X25519(pk), NamedGroupParam::X25519(ss))
      }
      NamedGroupParam::Secp256r1MlKem768(elem) => {
        let (pk, ss) =
          elem.server_exchange(client_share, rng).map_err(|err| tls_err(err, false))?;
        (NamedGroupParam::Secp256r1MlKem768(pk), NamedGroupParam::Secp256r1MlKem768(ss))
      }
      NamedGroupParam::X25519MlKem768(elem) => {
        let (pk, ss) =
          elem.server_exchange(client_share, rng).map_err(|err| tls_err(err, false))?;
        (NamedGroupParam::X25519MlKem768(pk), NamedGroupParam::X25519MlKem768(ss))
      }
    })
  }
}

/// A version of [`NamedGroup`] with associated parameters.
#[derive(Debug)]
pub enum NamedGroupParam<A, B, C, D, E, F> {
  /// Secp256r1
  Secp256r1(A),
  /// Secp384r1
  Secp384r1(B),
  /// Secp521r1
  Secp521r1(C),
  /// X25519
  X25519(D),
  /// Secp256r1 and ML-KEM-768
  Secp256r1MlKem768(E),
  /// X25519 and ML-KEM-768
  X25519MlKem768(F),
}

impl<A, B, C, D, E, F> NamedGroupParam<A, B, C, D, E, F> {
  #[inline]
  pub(crate) const fn named_group(&self) -> NamedGroup {
    match self {
      NamedGroupParam::Secp256r1(_) => NamedGroup::Secp256r1,
      NamedGroupParam::Secp384r1(_) => NamedGroup::Secp384r1,
      NamedGroupParam::Secp521r1(_) => NamedGroup::Secp521r1,
      NamedGroupParam::X25519(_) => NamedGroup::X25519,
      NamedGroupParam::Secp256r1MlKem768(_) => NamedGroup::Secp256r1MlKem768,
      NamedGroupParam::X25519MlKem768(_) => NamedGroup::X25519MlKem768,
    }
  }
}

impl<A, B, C, D, E, F, T> AsRef<[T]> for NamedGroupParam<A, B, C, D, E, F>
where
  A: AsRef<[T]>,
  B: AsRef<[T]>,
  C: AsRef<[T]>,
  D: AsRef<[T]>,
  E: AsRef<[T]>,
  F: AsRef<[T]>,
{
  #[inline]
  fn as_ref(&self) -> &[T] {
    match self {
      NamedGroupParam::Secp256r1(el) => el.as_ref(),
      NamedGroupParam::Secp384r1(el) => el.as_ref(),
      NamedGroupParam::Secp521r1(el) => el.as_ref(),
      NamedGroupParam::X25519(el) => el.as_ref(),
      NamedGroupParam::Secp256r1MlKem768(el) => el.as_ref(),
      NamedGroupParam::X25519MlKem768(el) => el.as_ref(),
    }
  }
}

// `AsRef` because of third parties
impl<A, B, C, D, E, F, T> Lease<[T]> for NamedGroupParam<A, B, C, D, E, F>
where
  A: AsRef<[T]>,
  B: AsRef<[T]>,
  C: AsRef<[T]>,
  D: AsRef<[T]>,
  E: AsRef<[T]>,
  F: AsRef<[T]>,
{
  #[inline]
  fn lease(&self) -> &[T] {
    match self {
      NamedGroupParam::Secp256r1(el) => el.as_ref(),
      NamedGroupParam::Secp384r1(el) => el.as_ref(),
      NamedGroupParam::Secp521r1(el) => el.as_ref(),
      NamedGroupParam::X25519(el) => el.as_ref(),
      NamedGroupParam::Secp256r1MlKem768(el) => el.as_ref(),
      NamedGroupParam::X25519MlKem768(el) => el.as_ref(),
    }
  }
}

#[inline]
fn tls_err(_err: crate::Error, is_client: bool) -> crate::Error {
  let description =
    if is_client { AlertDescription::BadRecordMac } else { AlertDescription::IllegalParameter };
  crate::Error::TlsErrorReply(TlsError::DiffieHellmanError, description)
}
