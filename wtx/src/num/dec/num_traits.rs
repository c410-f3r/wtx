use crate::{
  misc::{Lease as _, LeaseMut as _},
  num::{
    Num, NumError, NumLen, SaturatingNum, TryingNum, WideningNum as _, WrappingNum,
    dec::{Dec, DecStorage},
    int_conv::u64u128,
  },
};

#[inline(always)]
const fn mantissa_opt<T, const N: usize>(value: u128) -> Option<u128>
where
  T: DecStorage,
{
  match value.checked_mul(u64u128(Dec::<T, N>::INTEGER_MULTIPLIER_U64)) {
    Some(elem) if elem <= T::MAX_U128 => Some(elem),
    _ => None,
  }
}

#[inline(always)]
fn from_wide_wrapping<T, U>(value: T) -> U
where
  T: Num,
  U: Num,
{
  let bytes = value.to_le_bytes();
  let mut rslt = U::Array::default();
  if let Some((elem, _)) = bytes.lease().split_at_checked(usize::from(U::BYTES_LEN)) {
    rslt.lease_mut().copy_from_slice(elem);
  }
  U::from_le_bytes(rslt)
}

#[expect(clippy::indexing_slicing, reason = "will never be out of bounds")]
#[inline(always)]
const fn u128_le_bytes<const M: usize>(value: u128) -> [u8; M] {
  const {
    assert!(M <= 16);
  }
  let bytes = value.to_le_bytes();
  let mut idx = 0;
  let mut rslt = [0; M];
  while idx < M {
    rslt[idx] = bytes[idx];
    idx = idx.wrapping_add(1);
  }
  rslt
}

// FIXME(STABLE): Implement `Num` for `Dec<T, N>` instead of specific types.
macro_rules! implementations {
  ($($ty:ty),* $(,)?) => {
    $(
      impl<const N: usize> Dec<$ty, N> {
        #[inline(always)]
        const fn from_mantissa_u128(value: u128) -> Self {
          Self::from_mantissa(<$ty>::from_le_bytes(u128_le_bytes::<{ size_of::<$ty>() }>(value)))
        }
      }

      impl<const N: usize> Num for Dec<$ty, N> {
        const MIN: Self = Self::from_mantissa(<$ty as Num>::MIN);
        const ZERO: Self = Self::from_mantissa(<$ty as Num>::ZERO);
        const ONE: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(1).unwrap());
        const TWO: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(2).unwrap());
        const THREE: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(3).unwrap());
        const FOUR: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(4).unwrap());
        const FIVE: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(5).unwrap());
        const SIX: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(6).unwrap());
        const SEVEN: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(7).unwrap());
        const EIGHT: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(8).unwrap());
        const NINE: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(9).unwrap());
        const TEN: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(10).unwrap());
        const ONE_HUNDRED: Self = Self::from_mantissa_u128(mantissa_opt::<$ty, N>(100).unwrap());
        const ONE_THOUSAND: Option<Self> = match mantissa_opt::<$ty, N>(1_000) {
          Some(elem) => Some(Self::from_mantissa_u128(elem)),
          None => None,
        };
        const TEN_THOUSAND: Option<Self> = match mantissa_opt::<$ty, N>(10_000) {
          Some(elem) => Some(Self::from_mantissa_u128(elem)),
          None => None,
        };
        const ONE_HUNDRED_THOUSAND: Option<Self> = match mantissa_opt::<$ty, N>(100_000) {
          Some(elem) => Some(Self::from_mantissa_u128(elem)),
          None => None,
        };
        const ONE_MILLION: Option<Self> = match mantissa_opt::<$ty, N>(1_000_000) {
          Some(elem) => Some(Self::from_mantissa_u128(elem)),
          None => None,
        };
        const TEN_MILLION: Option<Self> = match mantissa_opt::<$ty, N>(10_000_000) {
          Some(elem) => Some(Self::from_mantissa_u128(elem)),
          None => None,
        };
        const ONE_HUNDRED_MILLION: Option<Self> = match mantissa_opt::<$ty, N>(100_000_000) {
          Some(elem) => Some(Self::from_mantissa_u128(elem)),
          None => None,
        };
        const ONE_BILLION: Option<Self> = match mantissa_opt::<$ty, N>(1_000_000_000) {
          Some(elem) => Some(Self::from_mantissa_u128(elem)),
          None => None,
        };
        const MAX: Self = Self::from_mantissa(<$ty as Num>::MAX);

        const BITS_LEN: u16 = <$ty as Num>::BITS_LEN;
        const BYTES_LEN: u8 = <$ty as Num>::BYTES_LEN;
        const IS_SIGNED: bool = <$ty as Num>::IS_SIGNED;
        const MAX_DIGITS: usize = <$ty as Num>::MAX_DIGITS;
        const NUM_LEN: NumLen = <$ty as Num>::NUM_LEN;
        const STR_CAP: usize =
          if N == 0 { <$ty as Num>::STR_CAP } else { <$ty as Num>::STR_CAP + 1 };

        type Array = <$ty as Num>::Array;

        #[inline]
        fn from_le_bytes(array: Self::Array) -> Self {
          Self::from_mantissa(<$ty as Num>::from_le_bytes(array))
        }

        #[inline]
        fn is_sign_negative(self) -> bool {
          <$ty as Num>::is_sign_negative(self.0)
        }

        #[inline]
        fn is_sign_positive(self) -> bool {
          <$ty as Num>::is_sign_positive(self.0)
        }

        #[inline]
        fn to_le_bytes(self) -> Self::Array {
          <$ty as Num>::to_le_bytes(self.0)
        }
      }

      impl<const N: usize> SaturatingNum for Dec<$ty, N> {
        #[inline]
        fn saturating_add(self, rhs: Self) -> Self {
          Self(self.0.saturating_add(rhs.0))
        }

        #[inline]
        fn saturating_mul(self, rhs: Self) -> Self {
          match self.try_mul(rhs) {
            Ok(elem) => elem,
            Err(_) => {
              if self.is_sign_negative() != rhs.is_sign_negative() {
                Self::MIN
              } else {
                Self::MAX
              }
            }
          }
        }

        #[inline]
        fn saturating_sub(self, rhs: Self) -> Self {
          Self(self.0.saturating_sub(rhs.0))
        }
      }

      impl<const N: usize> TryingNum for Dec<$ty, N> {
        #[inline]
        fn try_add(&self, rhs: Self) -> crate::Result<Self> {
          Ok(Self(self.0.try_add(rhs.0)?))
        }

        #[inline]
        fn try_div(&self, rhs: Self) -> crate::Result<Self> {
          let fun = || {
            let integer_multiplier = Self::integer_multiplier();
            if Self::NUM_LEN.is_greater_than_32_bits()
              && let (elem, false) = self.0.overflowing_mul(integer_multiplier)
            {
              return elem.try_div(rhs.0).ok();
            }
            self
              .0
              .larger()
              .try_mul(integer_multiplier.larger())
              .ok()?
              .try_div(rhs.0.larger())
              .ok()?
              .try_into()
              .ok()
          };
          Ok(Self(fun().ok_or(NumError::DivOverflow)?))
        }

        #[inline]
        fn try_log10(&self) -> crate::Result<Self> {
          Err(crate::Error::UnsupportedOperation)
        }

        #[inline]
        fn try_mul(&self, rhs: Self) -> crate::Result<Self> {
          let fun = || {
            let integer_multiplier = Self::integer_multiplier();
            if Self::NUM_LEN.is_greater_than_32_bits()
              && let (elem, false) = self.0.overflowing_mul(rhs.0)
            {
              return elem.try_div(integer_multiplier).ok();
            }
            self
              .0
              .larger()
              .try_mul(rhs.0.larger())
              .and_then(|elem| elem.try_div(integer_multiplier.larger()))
              .ok()?
              .try_into()
              .ok()
          };
          Ok(Self(fun().ok_or(NumError::MulOverflow)?))
        }

        #[inline]
        fn try_pow_i32(&self, _exp: i32) -> crate::Result<Self> {
          Err(crate::Error::UnsupportedOperation)
        }

        #[inline]
        fn try_pow_u32(&self, _exp: u32) -> crate::Result<Self> {
          Err(crate::Error::UnsupportedOperation)
        }

        #[inline]
        fn try_rem(&self, rhs: Self) -> crate::Result<Self> {
          Ok(Self(self.0.try_rem(rhs.0)?))
        }

        #[inline]
        fn try_sqrt(&self) -> crate::Result<Self> {
          if self.is_sign_negative() {
            return Err(NumError::SqrtOverflow.into());
          }
          let multiplier = Self::integer_multiplier();
          let mantissa = match self.0.try_mul(multiplier) {
            Ok(elem) => elem.try_sqrt()?,
            Err(_) => {
              let root = self.0.larger().try_mul(multiplier.larger())?.try_sqrt()?;
              <$ty>::try_from(root).map_err(|_err| NumError::SqrtOverflow)?
            }
          };
          Ok(Self::from_mantissa(mantissa))
        }

        #[inline]
        fn try_sub(&self, rhs: Self) -> crate::Result<Self> {
          Ok(Self(self.0.try_sub(rhs.0)?))
        }
      }

      impl<const N: usize> WrappingNum for Dec<$ty, N> {
        #[inline]
        fn wrapping_abs(self) -> Self {
          Self(self.0.wrapping_abs())
        }

        #[inline]
        fn wrapping_add(self, rhs: Self) -> Self {
          Self(self.0.wrapping_add(rhs.0))
        }

        #[inline]
        fn wrapping_mul(self, rhs: Self) -> Self {
          let integer_multiplier = Self::integer_multiplier();
          if Self::NUM_LEN.is_greater_than_32_bits()
            && let (elem, false) = self.0.overflowing_mul(rhs.0)
          {
            return Self(elem.try_div(integer_multiplier).unwrap_or_default());
          }
          let rslt = self
            .0
            .larger()
            .wrapping_mul(rhs.0.larger())
            .try_div(integer_multiplier.larger())
            .unwrap_or_default();
          Self(from_wide_wrapping(rslt))
        }

        #[inline]
        fn wrapping_neg(self) -> Self {
          Self(self.0.wrapping_neg())
        }

        #[inline]
        fn wrapping_shl(self, rhs: u32) -> Self {
          Self(self.0.wrapping_shl(rhs))
        }

        #[inline]
        fn wrapping_shr(self, rhs: u32) -> Self {
          Self(self.0.wrapping_shr(rhs))
        }

        #[inline]
        fn wrapping_sub(self, rhs: Self) -> Self {
          Self(self.0.wrapping_sub(rhs.0))
        }
      }

      impl DecStorage for $ty {}
    )*
  };
}

implementations!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128);
