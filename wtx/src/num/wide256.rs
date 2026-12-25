use crate::num::{NumError, TryingNum};

pub(crate) type Limbs = (u128, u128);

pub(crate) const ZERO: Limbs = (0, 0);

#[inline(always)]
pub(crate) fn from_le_bytes(array: [u8; 32]) -> Limbs {
  let (low_slice, high_slice) = array.split_at(16);
  let high = u128::from_le_bytes(high_slice.try_into().unwrap_or_default());
  let low = u128::from_le_bytes(low_slice.try_into().unwrap_or_default());
  (high, low)
}

#[inline(always)]
pub(crate) fn to_le_bytes(lhs: Limbs) -> [u8; 32] {
  let mut array = [0u8; 32];
  let (low, high) = array.split_at_mut(16);
  low.copy_from_slice(&lhs.1.to_le_bytes());
  high.copy_from_slice(&lhs.0.to_le_bytes());
  array
}

#[inline(always)]
pub(crate) fn is_zero(lhs: Limbs) -> bool {
  lhs.0 == 0 && lhs.1 == 0
}

#[inline(always)]
pub(crate) fn div_rem(lhs: Limbs, rhs: Limbs) -> Option<(Limbs, Limbs)> {
  if is_zero(rhs) {
    return None;
  }
  if lhs < rhs {
    return Some((ZERO, lhs));
  }
  let shift = bits(lhs).wrapping_sub(bits(rhs));
  let mut rem = lhs;
  let mut shifted = shl(rhs, shift);
  let mut quotient = ZERO;
  for bit in (0..=shift).rev() {
    if rem >= shifted {
      rem = sub_unchecked(rem, shifted);
      quotient = with_bit(quotient, bit);
    }
    if bit > 0 {
      shifted = shr1(shifted);
    }
  }
  Some((quotient, rem))
}

#[inline(always)]
pub(crate) fn overflowing_add(lhs: Limbs, rhs: Limbs) -> (Limbs, bool) {
  let (low, carry) = lhs.1.carrying_add(rhs.1, false);
  let (high, overflow) = lhs.0.carrying_add(rhs.0, carry);
  ((high, low), overflow)
}

#[inline(always)]
pub(crate) fn overflowing_mul(lhs: Limbs, rhs: Limbs) -> (Limbs, bool) {
  let (low, carry0) = lhs.1.carrying_mul(rhs.1, 0);
  let (mid, carry1) = lhs.1.carrying_mul_add(rhs.0, carry0, 0);
  let (high, carry2) = lhs.0.carrying_mul_add(rhs.1, mid, 0);
  let overflow = carry1 != 0 || carry2 != 0 || (lhs.0 != 0 && rhs.0 != 0);
  ((high, low), overflow)
}

#[inline(always)]
pub(crate) fn overflowing_sub(lhs: Limbs, rhs: Limbs) -> (Limbs, bool) {
  let (low, borrow) = lhs.1.borrowing_sub(rhs.1, false);
  let (high, underflow) = lhs.0.borrowing_sub(rhs.0, borrow);
  ((high, low), underflow)
}

#[inline(always)]
pub(crate) fn log10(lhs: Limbs) -> Option<u32> {
  if is_zero(lhs) {
    return None;
  }
  let ten = (0, 10);
  let mut current = lhs;
  let mut log = 0u32;
  while current >= ten {
    current = div_rem(current, ten)?.0;
    log = log.wrapping_add(1);
  }
  Some(log)
}

#[inline(always)]
pub(crate) fn pow_u32<T>(mut base: T, mut exp: u32, overflow: NumError) -> crate::Result<T>
where
  T: TryingNum,
{
  let mut rslt = T::ONE;
  while exp > 0 {
    if exp & 1 == 1 {
      rslt = rslt.try_mul(base).map_err(|_err| overflow)?;
    }
    exp >>= 1;
    if exp > 0 {
      base = base.try_mul(base).map_err(|_err| overflow)?;
    }
  }
  Ok(rslt)
}

#[inline(always)]
pub(crate) fn wrapping_neg(lhs: Limbs) -> Limbs {
  overflowing_sub(ZERO, lhs).0
}

#[inline(always)]
pub(crate) fn wrapping_shl(lhs: Limbs, rhs: u32) -> Limbs {
  shl(lhs, rhs & 0b1111_1111)
}

#[inline(always)]
pub(crate) fn wrapping_shr(lhs: Limbs, rhs: u32) -> Limbs {
  shr(lhs, rhs & 0b1111_1111)
}

#[inline(always)]
const fn bits(lhs: Limbs) -> u32 {
  if lhs.0 > 0 {
    256u32.wrapping_sub(lhs.0.leading_zeros())
  } else {
    128u32.wrapping_sub(lhs.1.leading_zeros())
  }
}

#[inline(always)]
fn shl(lhs: Limbs, rhs: u32) -> Limbs {
  if rhs == 0 {
    return lhs;
  }
  if rhs < 128 {
    let carry_shift = 128u32.wrapping_sub(rhs);
    ((lhs.0 << rhs) | (lhs.1 >> carry_shift), lhs.1 << rhs)
  } else {
    (lhs.1 << rhs.wrapping_sub(128), 0)
  }
}

#[inline(always)]
const fn shr1(lhs: Limbs) -> Limbs {
  (lhs.0 >> 1, (lhs.1 >> 1) | (lhs.0 << 127))
}

#[inline(always)]
fn shr(lhs: Limbs, shift: u32) -> Limbs {
  if shift == 0 {
    return lhs;
  }
  if shift < 128 {
    let carry_shift = 128u32.wrapping_sub(shift);
    (lhs.0 >> shift, (lhs.1 >> shift) | (lhs.0 << carry_shift))
  } else {
    (0, lhs.0 >> shift.wrapping_sub(128))
  }
}

#[inline(always)]
fn sub_unchecked(lhs: Limbs, rhs: Limbs) -> Limbs {
  let (low, borrow) = lhs.1.borrowing_sub(rhs.1, false);
  let (high, _underflow) = lhs.0.borrowing_sub(rhs.0, borrow);
  (high, low)
}

#[inline(always)]
const fn with_bit(lhs: Limbs, bit: u32) -> Limbs {
  if bit < 128 {
    (lhs.0, lhs.1 | (1u128 << bit))
  } else {
    (lhs.0 | (1u128 << bit.wrapping_sub(128)), lhs.1)
  }
}
