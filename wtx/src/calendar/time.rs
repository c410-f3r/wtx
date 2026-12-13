mod format;
#[cfg(test)]
mod tests;

use crate::{
  calendar::{
    CalendarError, CalendarToken, Hour, IDuration, MINUTES_PER_HOUR, Microsecond, Millisecond,
    NANOSECONDS_PER_SECOND, SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE, Sixty,
    misc::nanoseconds_string, nanosecond::Nanosecond,
  },
  collections::{ArrayStr, ArrayStrU8},
  misc::int_conv::{i32i64, u8i32, u8u32, u16i32, u16u32, u32i64},
};
use core::{
  fmt::{Debug, Display, Formatter},
  hint::{cold_path, unreachable_unchecked},
};

/// Clock time with precision in nanoseconds.
//
// With a considerable and probably unworthy effort it is possible to save 2 bytes.
//
// | x      | xxxxxxxxxxxxxxxxxxxxxxxxxxxxxx | xxxxxx | xxxxxx | xxxxx |
// | unused | nanosecond                     | second | minute | hour  |
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Time {
  hour: Hour,
  minute: Sixty,
  second: Sixty,
  nanosecond: Nanosecond,
}

impl Time {
  /// Instance with the maximum allowed value of `23:59:59.999_999_999`
  pub const MAX: Self =
    Self::from_hms_nanoseconds(Hour::N23, Sixty::N59, Sixty::N59, Nanosecond::MAX);
  /// Instance with the minimum allowed value of `00:00:00.000_000_000`
  pub const ZERO: Self =
    Self::from_hms_nanoseconds(Hour::N0, Sixty::N0, Sixty::N0, Nanosecond::ZERO);

  /// New instance without precision in nanoseconds.
  #[inline]
  pub const fn from_hms(hour: Hour, minute: Sixty, second: Sixty) -> Self {
    Self { hour, minute, second, nanosecond: Nanosecond::ZERO }
  }

  /// New instance with precision in milliseconds.
  #[inline]
  pub const fn from_hms_milliseconds(
    hour: Hour,
    minute: Sixty,
    second: Sixty,
    millisecond: Millisecond,
  ) -> Self {
    Self::from_hms_nanoseconds(hour, minute, second, millisecond.to_nanoseconds())
  }

  /// New instance with precision in nanoseconds.
  #[inline]
  pub const fn from_hms_nanoseconds(
    hour: Hour,
    minute: Sixty,
    second: Sixty,
    nanosecond: Nanosecond,
  ) -> Self {
    Self { hour, minute, second, nanosecond }
  }

  /// New instance with precision in microseconds.
  #[inline]
  pub const fn from_hms_microseconds(
    hour: Hour,
    minute: Sixty,
    second: Sixty,
    microsecond: Microsecond,
  ) -> Self {
    Self::from_hms_nanoseconds(hour, minute, second, microsecond.to_nanoseconds())
  }

  /// Creates a new instance based on the string representation of the ISO-8601 specification.
  #[inline]
  pub fn from_iso8601(bytes: &[u8]) -> crate::Result<Self> {
    static TOKENS: &[CalendarToken] = &[
      CalendarToken::TwoDigitHour,
      CalendarToken::Colon,
      CalendarToken::TwoDigitMinute,
      CalendarToken::Colon,
      CalendarToken::TwoDigitSecond,
      CalendarToken::DotNanoseconds,
    ];
    Self::parse(bytes, TOKENS.iter().copied())
  }

  /// Computes `self + duration`, returning an error if an overflow occurred.
  #[inline]
  pub const fn add(self, duration: IDuration) -> Result<Self, CalendarError> {
    let (this, remaining) = match self.overflowing_add(duration) {
      Ok(elem) => elem,
      Err(err) => return Err(err),
    };
    if remaining != 0 {
      return Err(CalendarError::ArithmeticOverflow);
    }
    Ok(this)
  }

  /// Hours of a day.
  #[inline]
  pub const fn hour(self) -> Hour {
    self.hour
  }

  /// ISO-8601 string representation
  #[inline]
  pub fn iso8601(self) -> ArrayStrU8<18> {
    let mut array = ArrayStr::new();
    let _rslt0 = array.push_str(self.hour().num_str());
    let _rslt1 = array.push(':');
    let _rslt2 = array.push_str(self.minute().num_str());
    let _rslt3 = array.push(':');
    let _rslt4 = array.push_str(self.second().num_str());
    let nanosecond = self.nanosecond();
    if nanosecond.num() > 0 {
      let _rslt5 = array.push('.');
      let _rslt6 = array.push_str(&nanoseconds_string(nanosecond.num()));
    }
    array
  }

  /// Minutes of an hour.
  #[inline]
  pub const fn minute(self) -> Sixty {
    self.minute
  }

  /// Nanoseconds of a second.
  #[inline]
  pub const fn nanosecond(self) -> Nanosecond {
    self.nanosecond
  }

  /// Adds the given `duration` to the current time, returning the number of *seconds*
  /// in the integral number of days ignored from the addition.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn overflowing_add(self, duration: IDuration) -> Result<(Self, i64), CalendarError> {
    if duration.is_zero() {
      return Ok((self, 0));
    }
    // Will not overflow: 999_999_999 + 999_999_999 < i32::MAX
    let mut nanoseconds = self.nanosecond.num().cast_signed().wrapping_add(duration.nanoseconds());
    let Some(mut seconds) = u32i64(self.seconds_since_midnight()).checked_add(duration.seconds())
    else {
      cold_path();
      return Err(CalendarError::ArithmeticOverflow);
    };
    manage_out_of_bounds!(@one, 0, NANOSECONDS_PER_SECOND.cast_signed(), nanoseconds, seconds);
    let (day_seconds, this_hours, this_minutes, this_seconds) = Time::hms_from_seconds(seconds);
    let Some(days_in_seconds) = seconds.checked_sub(i32i64(day_seconds)) else {
      cold_path();
      return Err(CalendarError::ArithmeticOverflow);
    };
    Ok((
      Self::from_hms_nanoseconds(
        match Hour::from_num(this_hours) {
          Ok(elem) => elem,
          // SAFETY: `hms_from_seconds` keeps `hours` within bounds
          Err(_) => unsafe { unreachable_unchecked() },
        },
        match Sixty::from_num(this_minutes) {
          Ok(elem) => elem,
          // SAFETY: `hms_from_seconds` keeps `minutes` within bounds
          Err(_) => unsafe { unreachable_unchecked() },
        },
        match Sixty::from_num(this_seconds) {
          Ok(elem) => elem,
          // SAFETY: `hms_from_seconds` keeps `seconds` within bounds
          Err(_) => unsafe { unreachable_unchecked() },
        },
        match Nanosecond::from_num(nanoseconds.cast_unsigned()) {
          Ok(elem) => elem,
          // SAFETY: `manage_out_of_bounds` keeps `nanosecond` within bounds
          Err(_) => unsafe { unreachable_unchecked() },
        },
      ),
      days_in_seconds,
    ))
  }

  /// Subtracts the given `duration` from the current time, returning the number of *seconds*
  /// in the integral number of days ignored from the subtraction.
  #[inline]
  pub const fn overflowing_sub(self, duration: IDuration) -> Result<(Self, i64), CalendarError> {
    let (time, rhs) = match self.overflowing_add(duration.neg()) {
      Ok(elem) => elem,
      Err(err) => return Err(err),
    };
    #[expect(clippy::arithmetic_side_effects, reason = "`rhs` will never reach `i64::MAX`")]
    Ok((time, -rhs))
  }

  /// Seconds of a minute.
  #[inline]
  pub const fn second(self) -> Sixty {
    self.second
  }

  /// The total number of seconds since midnight (00:00:00).
  #[inline]
  pub const fn seconds_since_midnight(self) -> u32 {
    let mut rslt = (u8u32(self.hour().num())).wrapping_mul(u16u32(SECONDS_PER_HOUR));
    rslt = rslt.wrapping_add(u8u32(self.minute().num()).wrapping_mul(u8u32(SECONDS_PER_MINUTE)));
    rslt.wrapping_add(u8u32(self.second().num()))
  }

  /// Computes `self - duration`, returning an error if an underflow occurred.
  #[inline]
  pub const fn sub(self, duration: IDuration) -> Result<Self, CalendarError> {
    let (this, remaining) = match self.overflowing_sub(duration) {
      Ok(elem) => elem,
      Err(err) => return Err(err),
    };
    if remaining != 0 {
      return Err(CalendarError::ArithmeticOverflow);
    }
    Ok(this)
  }

  /// Returns a new instance truncated to millisecond precision.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn trunc_to_milliseconds(self) -> Self {
    let mut new = self;
    new.nanosecond = new.nanosecond.to_milliseconds().to_nanoseconds();
    new
  }

  /// Returns a new instance truncated to second precision.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn trunc_to_seconds(self) -> Self {
    let mut new = self;
    new.nanosecond = Nanosecond::ZERO;
    new
  }

  /// Returns a new instance truncated to microsecond precision.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn trunc_to_microseconds(self) -> Self {
    let mut new = self;
    new.nanosecond = new.nanosecond.to_microseconds().to_nanoseconds();
    new
  }

  #[expect(clippy::arithmetic_side_effects, reason = "divisors are constants")]
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "resulting values of divisions and modules don't extrapolate associated types"
  )]
  pub(crate) const fn hms_from_seconds(seconds: i64) -> (i32, u8, u8, u8) {
    let day_seconds = seconds.rem_euclid(u32i64(SECONDS_PER_DAY)) as i32;
    let hour = (day_seconds / u16i32(SECONDS_PER_HOUR)) as u8;
    let minute = ((day_seconds % u16i32(SECONDS_PER_HOUR)) / u8i32(MINUTES_PER_HOUR)) as u8;
    let second = (day_seconds % u8i32(SECONDS_PER_MINUTE)) as u8;
    (day_seconds, hour, minute, second)
  }
}

impl Debug for Time {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&self.iso8601())
  }
}

impl Default for Time {
  #[inline]
  fn default() -> Self {
    Self::ZERO
  }
}

impl Display for Time {
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(&self.iso8601())
  }
}

#[cfg(feature = "serde")]
mod serde {
  use crate::calendar::Time;
  use core::fmt;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, Visitor},
  };

  impl<'de> Deserialize<'de> for Time {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct LocalVisitor;

      impl Visitor<'_> for LocalVisitor {
        type Value = Time;

        #[inline]
        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a formatted time string")
        }

        #[inline]
        fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
        where
          E: Error,
        {
          Time::from_iso8601(v).map_err(E::custom)
        }

        #[inline]
        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          Time::from_iso8601(v.as_bytes()).map_err(E::custom)
        }
      }

      deserializer.deserialize_str(LocalVisitor)
    }
  }

  impl Serialize for Time {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serializer.serialize_str(&self.iso8601())
    }
  }
}
