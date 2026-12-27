use crate::num::{
  I256, Integer, Num, NumError, NumLen, OverflowingNum, SaturatingNum, SignedInteger, TryingNum,
  U256, UnsignedInteger, WrappingNum,
};
use core::{cmp::Ordering, hint::cold_path};

macro_rules! impl_float {
  ($(($ty:ty, $num_len:expr, $str_cap:expr)),* $(,)?) => {
    $(
      impl Num for $ty {
        const MIN: Self = <$ty>::MIN;
        const ZERO: Self = 0.0;
        const ONE: Self = 1.0;
        const TWO: Self = 2.0;
        const THREE: Self = 3.0;
        const FOUR: Self = 4.0;
        const FIVE: Self = 5.0;
        const SIX: Self = 6.0;
        const SEVEN: Self = 7.0;
        const EIGHT: Self = 8.0;
        const NINE: Self = 9.0;
        const TEN: Self = 10.0;
        const ONE_HUNDRED: Self = 100.0;
        const ONE_THOUSAND: Option<Self> = Some(1_000.0);
        const TEN_THOUSAND: Option<Self> = Some(10_000.0);
        const ONE_HUNDRED_THOUSAND: Option<Self> = Some(100_000.0);
        const ONE_MILLION: Option<Self> = Some(1_000_000.0);
        const TEN_MILLION: Option<Self> = Some(10_000_000.0);
        const ONE_HUNDRED_MILLION: Option<Self> = Some(100_000_000.0);
        const ONE_BILLION: Option<Self> = Some(1_000_000_000.0);
        const MAX: Self = <$ty>::MAX;

        #[expect(clippy::as_conversions, clippy::cast_possible_truncation, reason = "never overflows")]
        const BITS_LEN: u16 = (size_of::<$ty>() * 8) as u16;
        #[expect(clippy::as_conversions, clippy::cast_possible_truncation, reason = "never overflows")]
        const BYTES_LEN: u8 = size_of::<$ty>() as u8;
        const IS_SIGNED: bool = true;
        const NUM_LEN: NumLen = $num_len;
        const STR_CAP: usize = $str_cap;

        type Array = [u8; size_of::<$ty>()];

        #[inline]
        fn from_le_bytes(array: Self::Array) -> Self {
          <$ty>::from_le_bytes(array)
        }

        #[inline]
        fn is_sign_negative(self) -> bool {
          <$ty>::is_sign_negative(self)
        }

        #[inline]
        fn is_sign_positive(self) -> bool {
          <$ty>::is_sign_positive(self)
        }

        #[inline]
        fn to_le_bytes(self) -> Self::Array {
          <$ty>::to_le_bytes(self)
        }
      }

      impl TryingNum for $ty {
        #[inline]
        fn try_add(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self + rhs)
        }

        #[inline]
        fn try_div(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self / rhs)
        }

        #[inline]
        fn try_log10(&self) -> crate::Result<Self> {
          cfg_select! {
            feature = "std" => Ok(self.log10()),
            _ => Err(crate::Error::UnsupportedOperation)
          }
        }

        #[inline]
        fn try_mul(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self * rhs)
        }

        #[inline]
        fn try_pow_i32(&self, _exp: i32) -> crate::Result<Self> {
          cfg_select! {
            feature = "std" => Ok(self.powi(_exp)),
            _ => Err(crate::Error::UnsupportedOperation)
          }
        }

        #[inline]
        fn try_pow_u32(&self, _exp: u32) -> crate::Result<Self> {
          cfg_select! {
            feature = "std" => Ok(self.powi(_exp.try_into()?)),
            _ => Err(crate::Error::UnsupportedOperation)
          }
        }

        #[inline]
        fn try_rem(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self % rhs)
        }

        #[inline]
        fn try_sqrt(&self) -> crate::Result<Self> {
          cfg_select! {
            feature = "std" => Ok(self.sqrt()),
            _ => Err(crate::Error::UnsupportedOperation)
          }
        }

        #[inline]
        fn try_sub(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self - rhs)
        }
      }
    )*
  };
}

macro_rules! impl_integer_num {
  (
    $ty:ty,
    $is_signed:expr,
    $num_len:expr,
    $str_cap:expr,
    $abs:expr,
    $one_thousand:expr,
    $ten_thousand:expr,
    $one_hundred_thousand:expr,
    $one_million:expr,
    $ten_million:expr,
    $one_hundred_million:expr,
    $one_billion:expr
  ) => {
    impl Num for $ty {
      const MIN: Self = <$ty>::MIN;
      const ZERO: Self = 0;
      const ONE: Self = 1;
      const TWO: Self = 2;
      const THREE: Self = 3;
      const FOUR: Self = 4;
      const FIVE: Self = 5;
      const SIX: Self = 6;
      const SEVEN: Self = 7;
      const EIGHT: Self = 8;
      const NINE: Self = 9;
      const TEN: Self = 10;
      const ONE_HUNDRED: Self = 100;
      const ONE_THOUSAND: Option<Self> = $one_thousand;
      const TEN_THOUSAND: Option<Self> = $ten_thousand;
      const ONE_HUNDRED_THOUSAND: Option<Self> = $one_hundred_thousand;
      const ONE_MILLION: Option<Self> = $one_million;
      const TEN_MILLION: Option<Self> = $ten_million;
      const ONE_HUNDRED_MILLION: Option<Self> = $one_hundred_million;
      const ONE_BILLION: Option<Self> = $one_billion;
      const MAX: Self = <$ty>::MAX;

      #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "never overflows"
      )]
      const BITS_LEN: u16 = (size_of::<$ty>() * 8) as u16;
      #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "never overflows"
      )]
      const BYTES_LEN: u8 = size_of::<$ty>() as u8;
      const IS_SIGNED: bool = $is_signed;
      const NUM_LEN: NumLen = $num_len;
      const STR_CAP: usize = $str_cap;

      type Array = [u8; size_of::<$ty>()];

      #[inline]
      fn from_le_bytes(array: Self::Array) -> Self {
        <$ty>::from_le_bytes(array)
      }

      #[allow(unused_comparisons, reason = "generic macro parameter")]
      #[inline]
      fn is_sign_negative(self) -> bool {
        self < 0
      }

      #[allow(unused_comparisons, reason = "generic macro parameter")]
      #[inline]
      fn is_sign_positive(self) -> bool {
        self >= 0
      }

      #[inline]
      fn to_le_bytes(self) -> Self::Array {
        <$ty>::to_le_bytes(self)
      }
    }

    impl OverflowingNum for $ty {
      #[inline]
      fn overflowing_add(self, rhs: Self) -> (Self, bool) {
        <$ty>::overflowing_add(self, rhs)
      }

      #[inline]
      fn overflowing_mul(self, rhs: Self) -> (Self, bool) {
        <$ty>::overflowing_mul(self, rhs)
      }

      #[inline]
      fn overflowing_sub(self, rhs: Self) -> (Self, bool) {
        <$ty>::overflowing_sub(self, rhs)
      }
    }

    impl SaturatingNum for $ty {
      #[inline]
      fn saturating_add(self, rhs: Self) -> Self {
        <$ty>::saturating_add(self, rhs)
      }

      #[inline]
      fn saturating_mul(self, rhs: Self) -> Self {
        <$ty>::saturating_mul(self, rhs)
      }

      #[inline]
      fn saturating_sub(self, rhs: Self) -> Self {
        <$ty>::saturating_sub(self, rhs)
      }
    }

    impl TryingNum for $ty {
      #[inline]
      fn try_add(&self, rhs: $ty) -> crate::Result<Self> {
        Ok(self.checked_add(rhs).ok_or(NumError::AddOverflow)?)
      }

      #[inline]
      fn try_div(&self, rhs: $ty) -> crate::Result<Self> {
        Ok(self.checked_div(rhs).ok_or(NumError::DivOverflow)?)
      }

      #[inline]
      fn try_log10(&self) -> crate::Result<Self> {
        let log = self.checked_ilog10().ok_or(NumError::Log10Overflow)?;
        Self::try_from(log).map_err(Into::into)
      }

      #[inline]
      fn try_mul(&self, rhs: $ty) -> crate::Result<Self> {
        Ok(self.checked_mul(rhs).ok_or(NumError::MulOverflow)?)
      }

      #[inline]
      fn try_pow_i32(&self, exp: i32) -> crate::Result<Self> {
        Ok(self.checked_pow(exp.try_into()?).ok_or(NumError::PowI32Overflow)?)
      }

      #[inline]
      fn try_pow_u32(&self, exp: u32) -> crate::Result<Self> {
        Ok(self.checked_pow(exp).ok_or(NumError::PowU32Overflow)?)
      }

      #[inline]
      fn try_rem(&self, rhs: $ty) -> crate::Result<Self> {
        Ok(self.checked_rem(rhs).ok_or(NumError::RemOverflow)?)
      }

      #[inline]
      fn try_sqrt(&self) -> crate::Result<Self> {
        Ok(self.isqrt())
      }

      #[inline]
      fn try_sub(&self, rhs: $ty) -> crate::Result<Self> {
        Ok(self.checked_sub(rhs).ok_or(NumError::SubOverflow)?)
      }
    }

    impl WrappingNum for $ty {
      #[inline]
      fn wrapping_abs(self) -> Self {
        ($abs)(self)
      }

      #[inline]
      fn wrapping_add(self, rhs: Self) -> Self {
        <$ty>::wrapping_add(self, rhs)
      }

      #[inline]
      fn wrapping_sub(self, rhs: Self) -> Self {
        <$ty>::wrapping_sub(self, rhs)
      }

      #[inline]
      fn wrapping_shl(self, rhs: u32) -> Self {
        <$ty>::wrapping_shl(self, rhs)
      }

      #[inline]
      fn wrapping_shr(self, rhs: u32) -> Self {
        <$ty>::wrapping_shr(self, rhs)
      }

      #[inline]
      fn wrapping_mul(self, rhs: Self) -> Self {
        <$ty>::wrapping_mul(self, rhs)
      }

      #[inline]
      fn wrapping_neg(self) -> Self {
        <$ty>::wrapping_neg(self)
      }
    }
  };
}

macro_rules! impl_integers {
  (
    $(
      [
        ($ity:ty, $uty:ty, $num_len:expr),
        ($ity_min:expr, $ity_max:expr),
        ($uty_min:expr, $uty_max:expr),
        (
          $one_thousand:expr,
          $ten_thousand:expr,
          $one_hundred_thousand:expr,
          $one_million:expr,
          $ten_million:expr,
          $one_hundred_million:expr,
          $one_billion:expr
        )
      ]
    ),* $(,)?
  ) => {
    $(
      impl_integer_num!(
        $ity,
        true,
        $num_len,
        const { crate::num::int_conv::u32usize(<$ity>::MAX.ilog10()) + 2 },
        <$ity>::wrapping_abs,
        $one_thousand,
        $ten_thousand,
        $one_hundred_thousand,
        $one_million,
        $ten_million,
        $one_hundred_million,
        $one_billion
      );
      impl_integer_num!(
        $uty,
        false,
        $num_len,
        const { crate::num::int_conv::u32usize(<$uty>::MAX.ilog10()) + 1 },
        core::convert::identity,
        $one_thousand,
        $ten_thousand,
        $one_hundred_thousand,
        $one_million,
        $ten_million,
        $one_hundred_million,
        $one_billion
      );

      impl Integer for $ity {
        const MIN_I128: i128 = $ity_min;
        const MAX_U128: u128 = $ity_max;

        type Unsigned = $uty;

        #[inline]
        fn from_parts(is_negative: bool, value: Self::Unsigned) -> crate::Result<Self> {
          if is_negative {
            match value.cmp(&<$ity>::MIN.unsigned_abs()) {
              Ordering::Equal => {
                cold_path();
                return Ok(<$ity>::MIN);
              },
              Ordering::Greater => {
                cold_path();
                return Err(NumError::InvalidIntegerParts.into());
              },
              Ordering::Less => {},
            }
            let rslt = <$ity>::try_from(value).map_err(|_err| NumError::InvalidIntegerParts)?;
            Ok(rslt.wrapping_neg())
          } else {
            if value > <$ity>::MAX.unsigned_abs() {
              cold_path();
              return Err(NumError::InvalidIntegerParts.into());
            }
            Ok(<$ity>::try_from(value).map_err(|_err| NumError::InvalidIntegerParts)?)
          }
        }

        #[inline]
        fn cast_unsigned(self) -> Self::Unsigned {
          <$ity>::cast_unsigned(self)
        }

        #[inline]
        fn try_neg(self) -> crate::Result<Self> {
          Ok(<$ity>::checked_neg(self).ok_or(NumError::NegOverflow)?)
        }

        #[inline]
        fn unsigned_abs(self) -> Self::Unsigned {
          <$ity>::unsigned_abs(self)
        }
      }

      impl Integer for $uty {
        const MIN_I128: i128 = $uty_min;
        const MAX_U128: u128 = $uty_max;

        type Unsigned = $uty;

        #[inline]
        fn from_parts(is_negative: bool, value: Self::Unsigned) -> crate::Result<Self> {
          if is_negative && value != 0 {
            cold_path();
            Err(NumError::InvalidIntegerParts.into())
          } else {
            Ok(value)
          }
        }

        #[inline]
        fn cast_unsigned(self) -> Self::Unsigned {
          self
        }

        #[inline]
        fn try_neg(self) -> crate::Result<Self> {
          Ok(<$uty>::checked_neg(self).ok_or(NumError::NegOverflow)?)
        }

        #[inline]
        fn unsigned_abs(self) -> Self::Unsigned {
          self
        }
      }

      impl SignedInteger for $ity {}

      impl UnsignedInteger for $uty {}
    )*
  };
}

macro_rules! impl_widening_num {
  ($(($ty:ty, $larger:ty)),* $(,)?) => {
    $(
      impl crate::num::WideningNum for $ty {
        type Larger = $larger;

        #[inline]
        fn larger(self) -> Self::Larger {
          self.into()
        }
      }
    )*
  };
}

impl_float!((f32, NumLen::B32, 15), (f64, NumLen::B64, 24)); // Largest in scientific notation form
// FIXME(STABLE): Use `From` and `TryFrom` in constants
impl_integers!(
  [(i8, u8, NumLen::B8), (-128, 127), (0, 255), (None, None, None, None, None, None, None)],
  [
    (i16, u16, NumLen::B16),
    (-32_768, 32_767),
    (0, 65_535),
    (Some(1_000), Some(10_000), None, None, None, None, None)
  ],
  [
    (i32, u32, NumLen::B32),
    (-2_147_483_648, 2_147_483_647),
    (0, 4_294_967_295),
    (
      Some(1_000),
      Some(10_000),
      Some(100_000),
      Some(1_000_000),
      Some(10_000_000),
      Some(100_000_000),
      Some(1_000_000_000)
    )
  ],
  [
    (i64, u64, NumLen::B64),
    (-9_223_372_036_854_775_808, 9_223_372_036_854_775_807),
    (0, 18_446_744_073_709_551_615),
    (
      Some(1_000),
      Some(10_000),
      Some(100_000),
      Some(1_000_000),
      Some(10_000_000),
      Some(100_000_000),
      Some(1_000_000_000)
    )
  ],
  [
    (i128, u128, NumLen::B128),
    (
      -170_141_183_460_469_231_731_687_303_715_884_105_728,
      170_141_183_460_469_231_731_687_303_715_884_105_727
    ),
    (0, 340_282_366_920_938_463_463_374_607_431_768_211_455),
    (
      Some(1_000),
      Some(10_000),
      Some(100_000),
      Some(1_000_000),
      Some(10_000_000),
      Some(100_000_000),
      Some(1_000_000_000)
    )
  ],
  [
    (isize, usize, if cfg!(target_pointer_width = "32") { NumLen::B32 } else { NumLen::B64 }),
    (
      if cfg!(target_pointer_width = "32") { -2_147_483_648 } else { -9_223_372_036_854_775_808 },
      if cfg!(target_pointer_width = "32") { 2_147_483_647 } else { 9_223_372_036_854_775_807 }
    ),
    (0, if cfg!(target_pointer_width = "32") { 4_294_967_295 } else { 18_446_744_073_709_551_615 }),
    (
      Some(1_000),
      Some(10_000),
      Some(100_000),
      Some(1_000_000),
      Some(10_000_000),
      Some(100_000_000),
      Some(1_000_000_000)
    )
  ],
);
impl_widening_num!(
  (i8, i16),
  (i16, i32),
  (i32, i64),
  (i64, i128),
  (i128, I256),
  (u8, u16),
  (u16, u32),
  (u32, u64),
  (u64, u128),
  (u128, U256),
);
