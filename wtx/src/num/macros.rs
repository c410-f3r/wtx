use crate::num::{
  ArithmeticError, Integer, Num, OverflowingNum, SaturatingNum, TryingNum, UnsignedInteger,
  WrappingNum,
};

macro_rules! impl_float {
  ($(($ty:ty, $str_cap:expr)),* $(,)?) => {
    $(
      impl Num for $ty {
        #[expect(clippy::as_conversions, clippy::cast_possible_truncation, reason = "never overflows")]
        const BITS_LEN: u8 = (size_of::<$ty>() * 8) as u8;
        #[expect(clippy::as_conversions, clippy::cast_possible_truncation, reason = "never overflows")]
        const BYTES_LEN: u8 = size_of::<$ty>() as u8;
        const IS_SIGNED: bool = true;
        const MAX: Self = <$ty>::MAX;
        const MIN: Self = <$ty>::MIN;
        const ONE: Self = 1.0;
        const STR_CAP: usize = $str_cap;
        const TEN: Self = 10.0;
        const TWO: Self = 2.0;
        const ZERO: Self = 0.0;

        type Array = [u8; size_of::<$ty>()];

        #[inline]
        fn from_le_bytes(array: Self::Array) -> Self {
          <$ty>::from_le_bytes(array)
        }

        #[inline]
        fn is_sign_negative(self) -> bool {
          self.is_sign_negative()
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
        fn try_sub(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self - rhs)
        }
      }
    )*
  };
}

macro_rules! impl_integer {
  ($((
    $ty:ty,
    $is_signed:expr,
    $str_cap:expr
  )),* $(,)?) => {
    $(
      impl Num for $ty {
        #[expect(clippy::as_conversions, clippy::cast_possible_truncation, reason = "never overflows")]
        const BITS_LEN: u8 = (size_of::<$ty>() * 8) as u8;
        #[expect(clippy::as_conversions, clippy::cast_possible_truncation, reason = "never overflows")]
        const BYTES_LEN: u8 = size_of::<$ty>() as u8;
        const IS_SIGNED: bool = $is_signed;
        const MAX: Self = <$ty>::MAX;
        const MIN: Self = <$ty>::MIN;
        const ONE: Self = 1;
        const STR_CAP: usize = $str_cap;
        const TEN: Self = 10;
        const TWO: Self = 2;
        const ZERO: Self = 0;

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
          Ok(self.checked_add(rhs).ok_or(ArithmeticError::AddOverflow)?)
        }

        #[inline]
        fn try_div(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self.checked_div(rhs).ok_or(ArithmeticError::DivOverflow)?)
        }

        #[inline]
        fn try_mul(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self.checked_mul(rhs).ok_or(ArithmeticError::MulOverflow)?)
        }

        #[inline]
        fn try_pow_i32(&self, exp: i32) -> crate::Result<Self> {
          Ok(self.checked_pow(exp.try_into()?).ok_or(ArithmeticError::PowI32Overflow)?)
        }

        #[inline]
        fn try_pow_u32(&self, exp: u32) -> crate::Result<Self> {
          Ok(self.checked_pow(exp).ok_or(ArithmeticError::PowU32Overflow)?)
        }

        #[inline]
        fn try_rem(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self.checked_rem(rhs).ok_or(ArithmeticError::RemOverflow)?)
        }

        #[inline]
        fn try_sub(&self, rhs: $ty) -> crate::Result<Self> {
          Ok(self.checked_sub(rhs).ok_or(ArithmeticError::SubOverflow)?)
        }
      }

      impl WrappingNum for $ty {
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
      }
    )*
  }
}

macro_rules! impl_integers {
  ($( ($ity:ty, $uty:ty) ),* $(,)?) => {
    $(
      impl_integer!(($ity, true, const { crate::misc::int_conv::u32usize(<$ity>::MAX.ilog10()) + 2 }));
      impl_integer!(($uty, false, const { crate::misc::int_conv::u32usize(<$uty>::MAX.ilog10()) + 1 }));
    )*

    $(
      impl Integer for $ity {
        type UnsignedAbs = $uty;

        #[inline]
        fn unsigned_abs(self) -> Self::UnsignedAbs {
          <$ity>::unsigned_abs(self)
        }
      }

      impl Integer for $uty {
        type UnsignedAbs = $uty;

        #[inline]
        fn unsigned_abs(self) -> Self::UnsignedAbs {
          self
        }
      }

      impl UnsignedInteger for $uty {}
    )*
  };
}

impl_float!((f32, 15), (f64, 24)); // Largest in scientific notation form
impl_integers!((i8, u8), (i16, u16), (i32, u32), (i64, u64), (i128, u128), (isize, usize));
