use crate::calendar::CalendarError;

/// This particular structure can represent 1 to 366 days.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DayOfYear(u16);

impl DayOfYear {
  /// Instance with the minimum allowed value of `1`
  pub const ONE: Self = Self(1);
  /// Instance with the `365` value.
  pub const N365: Self = Self(365);
  /// Instance with the maximum allowed value of `366`
  pub const N366: Self = Self(366);

  /// Creates a new instance from a valid `num` number.
  #[inline]
  pub const fn from_num(num: u16) -> crate::Result<Self> {
    if num < 1 || num > 366 {
      return Err(crate::Error::Calendar(CalendarError::InvalidDayOfTheYear { received: num }));
    }
    Ok(Self(num))
  }

  // FIXME(STABLE): Remove when constants are supported
  #[inline]
  pub(crate) const fn from_num_unchecked(num: u16) -> Self {
    Self(num)
  }

  /// Integer representation
  #[inline]
  pub const fn num(&self) -> u16 {
    self.0
  }
}

impl TryFrom<u16> for DayOfYear {
  type Error = crate::Error;

  #[inline]
  fn try_from(from: u16) -> Result<Self, Self::Error> {
    Self::from_num(from)
  }
}
