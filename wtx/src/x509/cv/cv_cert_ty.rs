/// Chain Validation - Certificate type
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CvCertTy {
  /// End entity certificate.
  EndEntity,
  /// Intermediate CA certificate.
  Intermediate,
  /// Trust anchor certificate.
  TrustAnchor,
}

impl CvCertTy {
  #[inline]
  pub(crate) const fn from_booleans(is_ee: bool, is_trust_anchor: bool) -> Self {
    if is_trust_anchor {
      Self::TrustAnchor
    } else if is_ee {
      Self::EndEntity
    } else {
      Self::Intermediate
    }
  }
}
