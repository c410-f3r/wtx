use crate::collections::{LinearStorageLen, Vector};
use alloc::{string::String, vec::Vec};

/// Reserves capacity for at least `additional` more elements.
pub trait Reserve {
  /// Reserves capacity for at least `additional` more elements.
  fn reserve(&mut self, additional: usize) -> crate::Result<()>;
}

impl<T> Reserve for &mut T
where
  T: Reserve,
{
  #[inline]
  fn reserve(&mut self, additional: usize) -> crate::Result<()> {
    (**self).reserve(additional)
  }
}

impl<T> Reserve for Vec<T> {
  #[inline]
  fn reserve(&mut self, additional: usize) -> crate::Result<()> {
    Vec::reserve(self, additional);
    Ok(())
  }
}

impl<L, T> Reserve for Vector<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn reserve(&mut self, additional: usize) -> crate::Result<()> {
    Vector::reserve(self, L::from_usize(additional)?)
  }
}

impl Reserve for String {
  #[inline]
  fn reserve(&mut self, additional: usize) -> crate::Result<()> {
    String::reserve(self, additional);
    Ok(())
  }
}
