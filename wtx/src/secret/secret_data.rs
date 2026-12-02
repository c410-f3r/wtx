use core::ops::Deref;

/// Secret data
pub trait SecretData: Sized {
  /// Representation source
  type ReprSrc<'this>: Deref;

  /// New instance where `data` will be zeroed regardless if an error occurred.
  fn from_mut(data: &mut <Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self>;

  /// New instance where `data` is not zeroed. However, the source of `data` must be zeroed
  /// afterwards.
  fn from_ref(data: &<Self::ReprSrc<'_> as Deref>::Target) -> crate::Result<Self>;

  /// Representation source
  fn repr_src(&self) -> crate::Result<Self::ReprSrc<'_>>;
}
