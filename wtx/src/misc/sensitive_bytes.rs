use crate::misc::WriteZeros;
use core::{
  fmt::{Debug, Formatter},
  ops::{Deref, DerefMut},
};

/// Bytes that are zeroed when dropped. See `Secret` for a more confidential container.
pub struct SensitiveBytes<WZ>
where
  WZ: WriteZeros + ?Sized,
{
  data: WZ,
}

impl<WZ> SensitiveBytes<WZ>
where
  WZ: WriteZeros,
{
  /// New instance
  #[inline]
  pub const fn new(data: WZ) -> Self {
    Self { data }
  }
}

impl<WZ> Debug for SensitiveBytes<WZ>
where
  WZ: WriteZeros,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.debug_tuple("SensitiveBytes").finish()
  }
}

impl<WZ> Deref for SensitiveBytes<WZ>
where
  WZ: WriteZeros,
{
  type Target = WZ;

  #[inline]
  fn deref(&self) -> &Self::Target {
    &self.data
  }
}

impl<WZ> DerefMut for SensitiveBytes<WZ>
where
  WZ: WriteZeros,
{
  #[inline]
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.data
  }
}

impl<WZ> Drop for SensitiveBytes<WZ>
where
  WZ: WriteZeros + ?Sized,
{
  #[inline]
  fn drop(&mut self) {
    self.data.write_zeros();
  }
}

#[cfg(feature = "database")]
mod database {
  use crate::{
    codec::{Decode, Encode},
    database::{Database, Typed},
    misc::{SensitiveBytes, WriteZeros},
  };

  impl<'de, WZ, DB> Decode<'de, DB> for SensitiveBytes<WZ>
  where
    WZ: Decode<'de, DB> + WriteZeros,
    DB: Database,
  {
    #[inline]
    fn decode(dw: &mut DB::DecodeWrapper<'de, '_, '_>) -> Result<Self, DB::Error> {
      let data: WZ = Decode::<'_, DB>::decode(dw)?;
      Ok(Self::new(data))
    }
  }

  impl<WZ, DB> Encode<DB> for SensitiveBytes<WZ>
  where
    WZ: Encode<DB> + WriteZeros,
    DB: Database,
  {
    #[inline]
    fn encode(&self, ew: &mut DB::EncodeWrapper<'_, '_, '_>) -> Result<(), DB::Error> {
      <WZ as Encode<DB>>::encode(self, ew)
    }
  }

  impl<WZ, DB> Typed<DB> for SensitiveBytes<WZ>
  where
    WZ: WriteZeros + Typed<DB>,
    DB: Database,
  {
    #[inline]
    fn runtime_ty(&self) -> Option<DB::Ty> {
      None
    }

    #[inline]
    fn static_ty() -> Option<DB::Ty> {
      None
    }
  }
}
