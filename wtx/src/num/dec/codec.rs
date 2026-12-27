#[cfg(feature = "serde")]
mod serde;

use crate::num::dec::{Dec, DecStorage};
use core::{
  fmt::{Display, Formatter},
  ops::{Deref, DerefMut},
};

/// Decodes/Encodes using the mantissa. For example, a `1234` mantissa is a `12.34` number when
/// `N = 2`.
///
/// Intended for exactness and performance when both ends understand the protocol.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct DecMantissa<T, const N: usize>(Dec<T, N>)
where
  T: DecStorage;

/// Decodes/Encodes as a number.
///
/// Intended for easy-to-use and interoperability.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct DecNum<T, const N: usize>(Dec<T, N>)
where
  T: DecStorage;

/// Decodes/Encodes as a string.
///
/// Intended for exactness and interoperability.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct DecStr<T, const N: usize>(Dec<T, N>)
where
  T: DecStorage;

macro_rules! implementations {
  ($($name:ident),* $(,)?) => {
    $(
      impl<T, const N: usize> $name<T, N>
      where
        T: DecStorage,
      {
        /// Returns the underlying data
        #[inline]
        pub const fn new(inner: Dec<T, N>) -> Self {
          Self(inner)
        }

        /// Immutable accessor
        #[inline]
        pub const fn inner(self) -> Dec<T, N> {
          self.0
        }

        /// Mutable accessor
        #[inline]
        pub const fn inner_mut(&mut self) -> &mut Dec<T, N> {
          &mut self.0
        }
      }

      impl<T, const N: usize> Deref for $name<T, N>
      where
        T: DecStorage,
      {
        type Target = Dec<T, N>;

        #[inline]
        fn deref(&self) -> &Self::Target {
          &self.0
        }
      }

      impl<T, const N: usize> DerefMut for $name<T, N>
      where
        T: DecStorage,
      {
        #[inline]
        fn deref_mut(&mut self) -> &mut Self::Target {
          &mut self.0
        }
      }

      impl<T, const N: usize> Display for $name<T, N>
      where
        T: DecStorage,
      {
        #[inline]
        fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
          f.write_str(self.nstr().as_str())
        }
      }

      impl<T, const N: usize> From<Dec<T, N>> for $name<T, N>
      where
        T: DecStorage,
      {
        #[inline]
        fn from(value: Dec<T, N>) -> Self {
          Self(value)
        }
      }

      impl<T, const N: usize> From<$name<T, N>> for Dec<T, N>
      where
        T: DecStorage,
      {
        #[inline]
        fn from(value: $name<T, N>) -> Self {
          value.0
        }
      }
    )*
  };
}

implementations!(DecMantissa, DecNum, DecStr);
