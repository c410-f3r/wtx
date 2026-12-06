use crate::misc::{Lease, LeaseMut};

/// Wrapper used to work around coherence rules.
#[derive(Debug)]
pub struct Wrapper<T>(
  /// Element
  pub T,
);

impl<T> Lease<T> for Wrapper<T> {
  #[inline]
  fn lease(&self) -> &T {
    &self.0
  }
}

impl<T> Lease<Wrapper<T>> for Wrapper<T> {
  #[inline]
  fn lease(&self) -> &Wrapper<T> {
    self
  }
}

impl<T> LeaseMut<T> for Wrapper<T> {
  #[inline]
  fn lease_mut(&mut self) -> &mut T {
    &mut self.0
  }
}

impl<T> LeaseMut<Wrapper<T>> for Wrapper<T> {
  #[inline]
  fn lease_mut(&mut self) -> &mut Wrapper<T> {
    self
  }
}

#[cfg(feature = "serde")]
mod serde {
  use crate::misc::{Wrapper, serialize_seq_with_serde};
  use core::{cell::RefCell, fmt::Display};
  use serde::{Serialize, Serializer, ser::Error as _};

  impl<ELEM, ERR, T> Serialize for Wrapper<Wrapper<T>>
  where
    ERR: Display,
    T: Clone + Iterator<Item = Result<ELEM, ERR>>,
    ELEM: Serialize,
  {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serialize_seq_with_serde(serializer, self.0.0.clone())
    }
  }

  impl<ELEM, ERR, T> Serialize for Wrapper<RefCell<T>>
  where
    ERR: Display,
    T: Iterator<Item = Result<ELEM, ERR>>,
    ELEM: Serialize,
  {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let Some(mut borrow) = self.0.try_borrow_mut().ok() else {
        return Err(S::Error::custom(
          crate::Error::WrapperSerializationDoesNotExpectConcurrentAccess,
        ));
      };
      serialize_seq_with_serde(serializer, &mut *borrow)
    }
  }
}
