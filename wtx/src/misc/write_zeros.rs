use crate::{
  collections::{LinearStorageLen, Vector},
  misc::memset_slice_volatile,
};

/// Only instances that can be trivially zeroized implement this trait.
pub trait WriteZeros: private::Sealed {
  /// Uses volatile operations to zeroize elements
  fn write_zeros(&mut self);
}

impl<T> private::Sealed for &mut T where T: WriteZeros + ?Sized {}
impl<T> WriteZeros for &mut T
where
  T: WriteZeros + ?Sized,
{
  #[inline]
  fn write_zeros(&mut self) {
    (**self).write_zeros();
  }
}

impl private::Sealed for [u8] {}
impl WriteZeros for [u8] {
  #[inline]
  fn write_zeros(&mut self) {
    memset_slice_volatile(self, 0);
  }
}

impl<const N: usize> private::Sealed for [u8; N] {}
impl<const N: usize> WriteZeros for [u8; N] {
  #[inline]
  fn write_zeros(&mut self) {
    let slice: &mut [u8] = self;
    slice.write_zeros();
  }
}

impl<L> private::Sealed for Vector<L, u8> where L: LinearStorageLen {}
impl<L> WriteZeros for Vector<L, u8>
where
  L: LinearStorageLen,
{
  #[inline]
  fn write_zeros(&mut self) {
    let slice: &mut [u8] = self;
    slice.write_zeros();
  }
}

impl private::Sealed for str {}
impl WriteZeros for str {
  #[inline]
  fn write_zeros(&mut self) {
    // SAFETY: `\0` is ASCII. Not printable but still ASCII.
    let slice = unsafe { self.as_bytes_mut() };
    slice.write_zeros();
  }
}

mod private {
  #[allow(unnameable_types, reason = "intended behavior")]
  pub trait Sealed {}
}
