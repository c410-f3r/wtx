#[cfg(feature = "serde")]
mod serde;

use crate::fixed_decimal::{FixedDecimal, FixedDecimalStorage};
use core::ops::{Deref, DerefMut};

/// Decodes/Encodes using the mantissa. For example, a `1234` mantissa is a `12.34` number when
/// `N = 2`.
///
/// Intended for exactness and performance when both ends understand the protocol.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct FixedDecimalMantissa<T, const N: usize>(FixedDecimal<T, N>)
where
  T: FixedDecimalStorage;

/// Decodes/Encodes as a number.
///
/// Intended for easy-to-use and interoperability.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct FixedDecimalNum<T, const N: usize>(FixedDecimal<T, N>)
where
  T: FixedDecimalStorage;

/// Decodes/Encodes as a string.
///
/// Intended for exactness and interoperability.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct FixedDecimalStr<T, const N: usize>(FixedDecimal<T, N>)
where
  T: FixedDecimalStorage;

macro_rules! implementations {
  ($($name:ident),* $(,)?) => {
    $(
      impl<T, const N: usize> $name<T, N>
      where
        T: FixedDecimalStorage,
      {
        /// Returns the underlying data
        #[inline]
        pub const fn new(inner: FixedDecimal<T, N>) -> Self {
          Self(inner)
        }

        /// Immutable accessor
        #[inline]
        pub const fn inner(self) -> FixedDecimal<T, N> {
          self.0
        }

        /// Mutable accessor
        #[inline]
        pub const fn inner_mut(&mut self) -> &mut FixedDecimal<T, N> {
          &mut self.0
        }
      }

      impl<T, const N: usize> Deref for $name<T, N>
      where
        T: FixedDecimalStorage,
      {
        type Target = FixedDecimal<T, N>;

        #[inline]
        fn deref(&self) -> &Self::Target {
          &self.0
        }
      }

      impl<T, const N: usize> DerefMut for $name<T, N>
      where
        T: FixedDecimalStorage,
      {
        #[inline]
        fn deref_mut(&mut self) -> &mut Self::Target {
          &mut self.0
        }
      }

      impl<T, const N: usize> From<FixedDecimal<T, N>> for $name<T, N>
      where
        T: FixedDecimalStorage,
      {
        #[inline]
        fn from(value: FixedDecimal<T, N>) -> Self {
          Self(value)
        }
      }

      impl<T, const N: usize> From<$name<T, N>> for FixedDecimal<T, N>
      where
        T: FixedDecimalStorage,
      {
        #[inline]
        fn from(value: $name<T, N>) -> Self {
          value.0
        }
      }
    )*
  };
}

implementations!(FixedDecimalMantissa, FixedDecimalNum, FixedDecimalStr);
