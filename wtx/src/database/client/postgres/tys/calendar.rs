use crate::{
  calendar::{Date, Datetime, Day, Month, Nanosecond, SECONDS_PER_DAY, Time, Utc, Year},
  codec::{Decode, Encode},
  collections::ShortStrU8,
  database::{
    DatabaseError, Typed,
    client::postgres::{Postgres, PostgresDecodeWrapper, PostgresEncodeWrapper, PostgresError, Ty},
  },
  misc::TryArithmetic as _,
};

const PG_EPOCH: Datetime<Utc> = Datetime::new(
  if let Ok(date) = Date::from_ymd(
    if let Ok(year) = Year::from_num(2000) {
      year
    } else {
      panic!();
    },
    Month::January,
    Day::N1,
  ) {
    date
  } else {
    panic!();
  },
  Time::ZERO,
  Utc,
);
const PG_MIN: Datetime<Utc> = Datetime::new(
  if let Ok(date) = Date::from_ymd(
    if let Ok(year) = Year::from_num(-4713) {
      year
    } else {
      panic!();
    },
    Month::January,
    Day::N1,
  ) {
    date
  } else {
    panic!();
  },
  Time::ZERO,
  Utc,
);

impl<E> Decode<'_, Postgres<E>> for Datetime<Utc>
where
  E: From<crate::Error>,
{
  #[inline]
  fn decode(dw: &mut PostgresDecodeWrapper<'_, '_>) -> Result<Self, E> {
    let microseconds: i64 = Decode::<Postgres<E>>::decode(dw)?;
    Ok(match microseconds {
      i64::MAX => Datetime::MAX,
      i64::MIN => Datetime::MIN,
      _ => {
        let (epoch_seconds, _) = PG_EPOCH.timestamp_seconds_and_nanoseconds();
        let this_seconds = microseconds.div_euclid(1_000_000);
        let this_nanoseconds =
          u32::try_from(microseconds.rem_euclid(1_000_000)).map_err(From::from)?;
        let ts_diff = epoch_seconds.wrapping_add(this_seconds);
        Datetime::from_timestamp_seconds_and_nanoseconds(
          ts_diff,
          Nanosecond::from_num(this_nanoseconds.wrapping_mul(1_000)).map_err(crate::Error::from)?,
        )
        .map_err(crate::Error::from)?
      }
    })
  }
}
impl<E> Encode<Postgres<E>> for Datetime<Utc>
where
  E: From<crate::Error>,
{
  #[inline]
  fn encode(&self, ew: &mut PostgresEncodeWrapper<'_>) -> Result<(), E> {
    match self {
      el if el == &Datetime::MAX => Encode::<Postgres<E>>::encode(&i64::MAX, ew),
      el if el == &Datetime::MIN => Encode::<Postgres<E>>::encode(&i64::MIN, ew),
      _ => {
        if self < &PG_MIN {
          return Err(E::from(PostgresError::TimeStructureOverflow.into()));
        }
        let (this_seconds, this_nanoseconds) = self.timestamp_seconds_and_nanoseconds();
        if !this_nanoseconds.num().is_multiple_of(1_000) {
          return Err(E::from(PostgresError::TimeStructureWithGreaterPrecision.into()));
        }
        let this_microseconds = this_nanoseconds.num() / 1_000;
        let (epoch_seconds, _) = PG_EPOCH.timestamp_seconds_and_nanoseconds();
        let seconds_diff = this_seconds.wrapping_sub(epoch_seconds).wrapping_mul(1_000_000);
        let rslt = seconds_diff.wrapping_add(this_microseconds.into());
        Encode::<Postgres<E>>::encode(&rslt, ew)
      }
    }
  }
}
impl<E> Typed<Postgres<E>> for Datetime<Utc>
where
  E: From<crate::Error>,
{
  #[inline]
  fn runtime_ty(&self) -> Option<Ty> {
    <Self as Typed<Postgres<E>>>::static_ty()
  }

  #[inline]
  fn static_ty() -> Option<Ty> {
    Some(Ty::Timestamptz)
  }
}

impl<E> Decode<'_, Postgres<E>> for Date
where
  E: From<crate::Error>,
{
  #[inline]
  fn decode(dw: &mut PostgresDecodeWrapper<'_, '_>) -> Result<Self, E> {
    let days: i32 = Decode::<Postgres<E>>::decode(dw)?;
    Ok(match days {
      i32::MAX => Date::MAX,
      i32::MIN => Date::MIN,
      _ => {
        let days_in_seconds = i64::from(SECONDS_PER_DAY).wrapping_mul(days.into());
        let timestamp =
          days_in_seconds.wrapping_add(PG_EPOCH.timestamp_seconds_and_nanoseconds().0);
        Datetime::from_timestamp_seconds(timestamp).map_err(crate::Error::from)?.date()
      }
    })
  }
}

impl<E> Encode<Postgres<E>> for Date
where
  E: From<crate::Error>,
{
  #[inline]
  fn encode(&self, ew: &mut PostgresEncodeWrapper<'_>) -> Result<(), E> {
    match self {
      el if el == &Date::MAX => Encode::<Postgres<E>>::encode(&i32::MAX, ew),
      el if el == &Date::MIN => Encode::<Postgres<E>>::encode(&i32::MIN, ew),
      _ => {
        if self < &PG_MIN.date() {
          return Err(E::from(
            DatabaseError::UnexpectedValueFromBytes {
              expected: ShortStrU8::new_truncated_u8("date"),
            }
            .into(),
          ));
        }
        let this_timestamp =
          Datetime::new(*self, Time::ZERO, Utc).timestamp_seconds_and_nanoseconds().0;
        let diff = this_timestamp.wrapping_sub(PG_EPOCH.timestamp_seconds_and_nanoseconds().0);
        let days = diff.try_div(i64::from(SECONDS_PER_DAY))?;
        Encode::<Postgres<E>>::encode(&i32::try_from(days).map_err(crate::Error::from)?, ew)
      }
    }
  }
}
impl<E> Typed<Postgres<E>> for Date
where
  E: From<crate::Error>,
{
  #[inline]
  fn runtime_ty(&self) -> Option<Ty> {
    <Self as Typed<Postgres<E>>>::static_ty()
  }

  #[inline]
  fn static_ty() -> Option<Ty> {
    Some(Ty::Date)
  }
}

test!(date, Date, Date::from_ymd(4.try_into().unwrap(), Month::January, Day::N6).unwrap());
test!(
  datetime,
  Datetime<Utc>,
  Datetime::from_timestamp_seconds_and_nanoseconds(123456789, Nanosecond::from_num(12000).unwrap())
    .unwrap()
);
