// 1. Valid instances
//
// In a double ended queue it is possible to store elements in 2 logical ways.
//
// 1.1. Contiguous
//
// No boundary intersections
//
// |   |   | A | B | C |   |   |   |   |
//
// 1.2. Wrapping
//
// The order doesn't matter, front elements will always stay at the right-hand-side
// and back elements will always stay at the left-hand-side.
//
// 1.2.1 Pushing an element to the back of the queue.
//
// |   |   |   |   |   |   |   | A | B |
// -------------------------------------
// | C |   |   |   |   |   |   | A | B |
//
// 1.2.2 Prepending an element to the front of the queue.
//
// | A | B |   |   |   |   |   |   |   |
// -------------------------------------
// | B | C |   |   |   |   |   |   | A |
//
// 2. Invalid instances
//
// It is impossible to exist a wrapping non-contiguous queue like in the following examples.
//
// |   | A | B |   | C |   |   |   |   |
//
// | B | C | D |   |   |   | A |   |   |

macro_rules! as_slices {
  ($empty:expr, $ptr:ident, $slice:ident, $this:expr, $($ref:tt)*) => {{
    let cap = $this.data.cap();
    let head = $this.head;
    let len = $this.data.len();
    let ptr = $this.data.$ptr();
    let front_len = front_len(cap, head, len);
    let back_len = len.wrapping_sub(front_len);
    // SAFETY: inner data is expected to point to valid memory
    let head_ptr = unsafe { ptr.add(head.usize()) };
    // SAFETY: `front_len` is within bounds
    let front = unsafe { $($ref)* *ptr::$slice(head_ptr, front_len.usize()) };
    let back = if back_len.usize() == 0 {
      $empty
    } else {
      // SAFETY: `back_len` is within bounds
      unsafe { $($ref)* *ptr::$slice(ptr, back_len.usize()) }
    };
    (front, back)
  }}
}

#[cfg(all(feature = "_bench", test))]
mod bench;
#[cfg(kani)]
mod kani;
#[cfg(test)]
mod tests;

use crate::{
  collections::{
    CollectionsError, ExpansionTy, LinearStorageLen, TryExtend, Vector, misc::drop_elements,
  },
  misc::{sum_slices_len, unlikely_unreachable},
};
use core::{
  fmt::{Debug, Formatter},
  mem::{DropGuard, needs_drop},
  ptr, slice,
};

/// [`Deque`] with a capacity limited by `u8`.
pub type DequeU8<T> = Deque<u8, T>;
/// [`Deque`] with a capacity limited by `u16`.
pub type DequeU16<T> = Deque<u16, T>;
/// [`Deque`] with a capacity limited by `u32`.
pub type DequeU32<T> = Deque<u32, T>;
/// [`Deque`] with a capacity limited by `usize`.
pub type DequeUsize<T> = Deque<usize, T>;

/// Errors of [Deque].
#[derive(Clone, Copy, Debug)]
pub enum DequeueError {
  #[doc = doc_single_elem_cap_overflow!()]
  PushFrontOverflow,
  #[doc = doc_reserve_overflow!()]
  ReserveOverflow,
  #[doc = doc_reserve_overflow!()]
  WithCapacityOverflow,
}

/// A double-ended queue implemented with a growable ring buffer.
//
// # Illustration
//
// |   |   | A | B | C | D |   |   |   |   |
//         |               |               |--> data.cap()
//         |
//         |----------------------------------> head
pub struct Deque<L, T>
where
  L: LinearStorageLen,
{
  data: Vector<L, T>,
  head: L,
}

impl<L, T> Deque<L, T>
where
  L: LinearStorageLen,
{
  const NEEDS_DROP: bool = needs_drop::<T>();

  /// Creates a new empty instance.
  #[inline]
  pub const fn new() -> Self {
    Self { data: Vector::new(), head: L::ZERO }
  }

  /// Constructs a new, empty instance with at least the specified capacity.
  #[inline]
  pub fn with_capacity(cap: L) -> crate::Result<Self> {
    Ok(Self {
      data: Vector::with_capacity(cap).map_err(|_err| DequeueError::WithCapacityOverflow)?,
      head: L::ZERO,
    })
  }

  /// Constructs a new, empty instance with the specified capacity.
  #[inline]
  pub fn with_exact_capacity(cap: L) -> crate::Result<Self> {
    Ok(Self {
      data: Vector::with_capacity(cap).map_err(|_err| DequeueError::WithCapacityOverflow)?,
      head: L::ZERO,
    })
  }

  /// Returns a raw pointer to the vector's buffer, or a dangling raw pointer
  /// valid for zero sized reads if the vector didn't allocate.
  #[inline]
  pub fn as_ptr(&self) -> *const T {
    self.data.as_ptr()
  }

  /// Returns an unsafe mutable pointer to the queue's buffer, or a dangling
  /// raw pointer valid for zero sized reads if the vector didn't allocate.
  #[inline]
  pub fn as_ptr_mut(&mut self) -> *mut T {
    self.data.as_mut_ptr()
  }

  /// Returns a pair of slices which contain, in order, the contents of the queue.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::with_capacity(8).unwrap();
  /// queue.push_front(3).unwrap();
  /// queue.push_back(1).unwrap();
  /// queue.push_back(2).unwrap();
  /// assert_eq!(queue.as_slices(), (&[3][..], &[1, 2][..]));
  /// ```
  #[inline]
  pub fn as_slices(&self) -> (&[T], &[T]) {
    as_slices!(&[][..], as_ptr, slice_from_raw_parts, self, &)
  }

  /// Mutable version of [`Self::as_slices`].
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_front(3);
  /// queue.push_back(1);
  /// queue.push_back(2);
  /// assert_eq!(queue.as_slices_mut(), (&mut [3][..], &mut [1, 2][..]));
  /// ```
  #[inline]
  pub fn as_slices_mut(&mut self) -> (&mut [T], &mut [T]) {
    as_slices!(&mut [][..], as_ptr_mut, slice_from_raw_parts_mut, self, &mut)
  }

  /// Returns the number of elements the queue can hold without reallocating.
  #[inline]
  pub fn cap(&self) -> L {
    self.data.cap()
  }

  /// Clears the queue, removing all values.
  #[inline]
  pub fn clear(&mut self) {
    self.truncate_back(L::ZERO);
  }

  /// Appends elements to the back of the instance so that the current length is equal to `et`.
  ///
  /// Does nothing if the calculated length is equal or less than the current length.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.expand_back(wtx::collections::ExpansionTy::Len(4), 1);
  /// assert_eq!(queue.as_slices(), (&[1, 1, 1, 1][..], &[][..]));
  /// ```
  #[inline(always)]
  pub fn expand_back(&mut self, et: ExpansionTy<L>, value: T) -> crate::Result<L>
  where
    T: Clone,
  {
    let len = self.data.len();
    let Some((additional, new_len)) = et.params(len) else {
      return Ok(L::ZERO);
    };
    let rr = self.prolong_back(additional)?;
    // SAFETY: elements were allocated
    unsafe {
      self.expand(additional, rr.begin, new_len, value);
    }
    Ok(additional)
  }

  /// Prepends elements to the front of the instance so that the current length is equal to `et`.
  ///
  /// Does nothing if the calculated length is equal or less than the current length.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.expand_front(wtx::collections::ExpansionTy::Len(4), 1);
  /// assert_eq!(queue.as_slices(), (&[1, 1, 1, 1][..], &[][..]));
  /// ```
  #[inline(always)]
  pub fn expand_front(&mut self, et: ExpansionTy<L>, value: T) -> crate::Result<(L, L)>
  where
    T: Clone,
  {
    let len = self.data.len();
    let Some((additional, new_len)) = et.params(len) else {
      return Ok((L::ZERO, L::ZERO));
    };
    let rr = self.prolong_front(additional)?;
    // SAFETY: elements were allocated
    unsafe {
      self.expand(additional, rr.begin, new_len, value);
    }
    self.head = rr.begin;
    Ok((additional, rr.head_shift))
  }

  /// Appends all elements of the iterator.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.extend_back_from_iter([1, 2]);
  /// assert_eq!(queue.len(), 2);
  /// ```
  #[inline]
  pub fn extend_back_from_iter(&mut self, ii: impl IntoIterator<Item = T>) -> crate::Result<()> {
    let iter = ii.into_iter();
    let _ = self.reserve_back(L::from_usize(iter.size_hint().0)?)?;
    for elem in iter {
      self.push_back(elem)?;
    }
    Ok(())
  }

  /// Prepends all elements of the iterator.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.extend_front_from_iter([1, 2]);
  /// assert_eq!(queue.len(), 2);
  /// ```
  #[inline]
  pub fn extend_front_from_iter(&mut self, ii: impl IntoIterator<Item = T>) -> crate::Result<()> {
    let iter = ii.into_iter();
    let _ = self.reserve_front(L::from_usize(iter.size_hint().0)?)?;
    for elem in iter {
      self.push_front(elem)?;
    }
    Ok(())
  }

  /// Provides a reference to the element at the given index.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_back(1);
  /// queue.push_back(3);
  /// assert_eq!(queue.get(0), Some(&1));
  /// ```
  #[inline]
  pub fn get(&self, mut idx: L) -> Option<&T> {
    if idx >= self.data.len() {
      return None;
    }
    idx = wrap_add_idx(self.data.cap(), self.head, idx);
    // SAFETY: `idx` points to valid memory
    let rslt = unsafe { self.data.as_ptr().add(idx.usize()) };
    // SAFETY: `idx` points to valid memory
    unsafe { Some(&*rslt) }
  }

  /// Mutable version of [`Self::get`].
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_back(1);
  /// queue.push_back(3);
  /// assert_eq!(queue.get_mut(0), Some(&mut 1));
  /// ```
  #[inline]
  pub fn get_mut(&mut self, mut idx: L) -> Option<&mut T> {
    if idx >= self.data.len() {
      return None;
    }
    idx = wrap_add_idx(self.data.cap(), self.head, idx);
    // SAFETY: `idx` points to valid memory
    let rslt = unsafe { self.data.as_ptr_mut().add(idx.usize()) };
    // SAFETY: `idx` points to valid memory
    unsafe { Some(&mut *rslt) }
  }

  /// Returns a front-to-back iterator.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_back(1);
  /// queue.push_front(3);
  /// let mut iter = queue.iter();
  /// assert_eq!(iter.next(), Some(&3));
  /// assert_eq!(iter.next(), Some(&1));
  /// assert_eq!(iter.next(), None);
  /// ```
  #[inline]
  pub fn iter(&self) -> impl Iterator<Item = &T> {
    let (front, back) = self.as_slices();
    front.iter().chain(back)
  }

  /// Mutable version of [`Self::iter`].
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_back(1);
  /// queue.push_front(3);
  /// let mut iter = queue.iter_mut();
  /// assert_eq!(iter.next(), Some(&mut 3));
  /// assert_eq!(iter.next(), Some(&mut 1));
  /// assert_eq!(iter.next(), None);
  /// ```
  #[inline]
  pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
    let (front, back) = self.as_slices_mut();
    front.iter_mut().chain(back)
  }

  /// Indicates whether the internal data wraps around the end of the buffer.
  #[inline]
  pub fn is_wrapping(&self) -> bool {
    is_wrapping(self.data.cap(), self.head, self.data.len())
  }

  /// Returns the last element.
  #[inline]
  pub fn last(&self) -> Option<&T> {
    self.get(self.len().try_sub(L::ONE).ok()?)
  }

  /// Returns the last mutable element.
  #[inline]
  pub fn last_mut(&mut self) -> Option<&mut T> {
    self.get_mut(self.len().try_sub(L::ONE).ok()?)
  }

  /// Returns the number of elements.
  #[inline]
  pub fn len(&self) -> L {
    self.data.len()
  }

  /// Removes the last element from the queue and returns it, or `None` if it is empty.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_back(1);
  /// queue.push_back(3);
  /// queue.pop_back();
  /// assert_eq!(queue.as_slices(), (&[1][..], &[][..]));
  /// ```
  #[inline]
  pub fn pop_back(&mut self) -> Option<T> {
    let new_len = self.data.len().try_sub(L::ONE).ok()?;
    let idx = wrap_add_idx(self.data.cap(), self.head, new_len);
    // SAFETY: is within bounds
    unsafe {
      self.data.set_len(new_len);
    }
    // SAFETY: `idx` points to valid memory
    let src = unsafe { self.data.as_ptr_mut().add(idx.usize()) };
    // SAFETY: `src` points to valid memory
    Some(unsafe { ptr::read(src) })
  }

  /// Removes the first element and returns it, or [`Option::None`] if the queue is empty.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_back(1);
  /// queue.push_back(3);
  /// queue.pop_front();
  /// assert_eq!(queue.as_slices(), (&[3][..], &[][..]));
  /// ```
  #[inline]
  pub fn pop_front(&mut self) -> Option<T> {
    let new_len = self.data.len().try_sub(L::ONE).ok()?;
    let prev_head = self.head;
    self.head = wrap_add_idx(self.data.cap(), prev_head, L::ONE);
    // SAFETY: is within bounds
    unsafe {
      self.data.set_len(new_len);
    }
    // SAFETY: `prev_head` points to valid memory
    let src = unsafe { self.data.as_ptr_mut().add(prev_head.usize()) };
    // SAFETY: `src` points to valid memory
    Some(unsafe { ptr::read(src) })
  }

  /// Appends an element to the back of the queue.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_back(1);
  /// queue.push_back(3);
  /// assert_eq!(queue.as_slices(), (&[1, 3][..], &[][..]));
  /// ```
  #[inline]
  pub fn push_back(&mut self, value: T) -> crate::Result<()> {
    let _ = self.reserve_back(L::ONE).map_err(|_err| DequeueError::PushFrontOverflow)?;
    let len = self.data.len();
    let idx = wrap_add_idx(self.data.cap(), self.head, len);
    // SAFETY: `idx` is within bounds
    let dst = unsafe { self.data.as_ptr_mut().add(idx.usize()) };
    // SAFETY: `dst` points to valid memory
    unsafe {
      ptr::write(dst, value);
    }
    // SAFETY: is within bounds
    unsafe {
      self.data.set_len(len.wrapping_add(L::ONE));
    }
    Ok(())
  }

  /// Prepends an element to the queue.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_front(1);
  /// queue.push_front(3);
  /// assert_eq!(queue.as_slices(), (&[3, 1][..], &[][..]));
  /// ```
  #[inline]
  pub fn push_front(&mut self, value: T) -> crate::Result<()> {
    let _ = self.reserve_front(L::ONE).map_err(|_err| DequeueError::PushFrontOverflow)?;
    let len = self.data.len();
    self.head = wrap_sub_idx(self.data.cap(), self.head, L::ONE);
    // SAFETY: `self.head` points to valid memory
    let dst = unsafe { self.data.as_ptr_mut().add(self.head.usize()) };
    // SAFETY: `dst` points to valid memory
    unsafe {
      ptr::write(dst, value);
    }
    // SAFETY: is within bounds
    unsafe {
      self.data.set_len(len.wrapping_add(L::ONE));
    }
    Ok(())
  }

  /// Reserves capacity for at least additional more elements to be inserted at the back of the
  /// queue.
  #[inline(always)]
  pub fn reserve_back(&mut self, additional: L) -> crate::Result<L> {
    let rr = self.prolong_back(additional)?;
    Ok(rr.head_shift)
  }

  /// Reserves capacity for at least additional more elements to be inserted at the front of the
  /// queue.
  #[inline(always)]
  pub fn reserve_front(&mut self, additional: L) -> crate::Result<L> {
    let rr = self.prolong_front(additional)?;
    Ok(rr.head_shift)
  }

  /// Shortens the queue, keeping the first `new_len` elements.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_front(1);
  /// queue.push_front(3);
  /// queue.push_back(5);
  /// queue.push_back(7);
  /// queue.truncate_back(2);
  /// assert_eq!(queue.as_slices(), (&[3, 1][..], &[][..]));
  /// queue.truncate_back(0);
  /// assert_eq!(queue.as_slices(), (&[][..], &[][..]));
  /// ```
  #[inline]
  pub fn truncate_back(&mut self, new_len: L) {
    let _rslt = self.truncate_back_to_buffer(&mut (), new_len);
  }

  /// See [`Self::truncate_back`]. Transfers elements to `buffer` instead of dropping them.
  #[inline]
  pub fn truncate_back_to_buffer<B>(&mut self, buffer: &mut B, new_len: L) -> crate::Result<()>
  where
    B: TryExtend<[T; 1]>,
  {
    let len = self.data.len();
    if new_len >= len {
      return Ok(());
    }
    let cap = self.data.cap();
    let old_front_len = front_len(cap, self.head, len);
    let old_back_len = len.wrapping_sub(old_front_len);
    let new_front_len = front_len(cap, self.head, new_len);
    let new_back_len = new_len.wrapping_sub(new_front_len);
    let removed_back = old_back_len.wrapping_sub(new_back_len);
    let removed_front = old_front_len.wrapping_sub(new_front_len);
    if Self::NEEDS_DROP {
      if removed_back > L::ZERO {
        // SAFETY: indices are within bounds
        unsafe {
          drop_elements(buffer, removed_back, new_back_len, self.data.as_ptr_mut())?;
        }
      }
      if removed_front > L::ZERO {
        let front_begin = wrap_add_idx(cap, self.head, new_front_len);
        // SAFETY: indices are within bounds
        unsafe {
          drop_elements(buffer, removed_front, front_begin, self.data.as_ptr_mut())?;
        }
      }
    }
    // SAFETY: is within bounds
    unsafe {
      self.data.set_len(new_len);
    }
    Ok(())
  }

  /// Shortens the queue, keeping the last `new_len` elements.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_front(1);
  /// queue.push_front(3);
  /// queue.push_back(5);
  /// queue.push_back(7);
  /// queue.truncate_front(2);
  /// assert_eq!(queue.as_slices(), (&[5, 7][..], &[][..]));
  /// queue.truncate_front(0);
  /// assert_eq!(queue.as_slices(), (&[][..], &[][..]));
  /// ```
  #[inline]
  pub fn truncate_front(&mut self, new_len: L) {
    let _rslt = self.truncate_front_to_buffer(&mut (), new_len);
  }

  /// See [`Self::truncate_front`]. Transfers elements to `buffer` instead of dropping them.
  #[inline]
  pub fn truncate_front_to_buffer<B>(&mut self, buffer: &mut B, new_len: L) -> crate::Result<()>
  where
    B: TryExtend<[T; 1]>,
  {
    let len = self.data.len();
    let diff = if let Ok(elem) = len.try_sub(new_len)
      && elem > L::ZERO
    {
      elem
    } else {
      return Ok(());
    };
    let cap = self.data.cap();
    let front_len = front_len(cap, self.head, len);
    let removed_front = front_len.min(diff);
    let removed_back = diff.wrapping_sub(removed_front);
    if Self::NEEDS_DROP {
      if removed_front > L::ZERO {
        // SAFETY: indices are within bounds
        unsafe {
          drop_elements(buffer, removed_front, self.head, self.data.as_ptr_mut())?;
        }
      }
      if removed_back > L::ZERO {
        // SAFETY: indices are within bounds
        unsafe {
          drop_elements(buffer, removed_back, L::ZERO, self.data.as_ptr_mut())?;
        }
      }
    }
    self.head = wrap_add_idx(cap, self.head, diff);
    // SAFETY: is within bounds
    unsafe {
      self.data.set_len(new_len);
    }
    Ok(())
  }

  pub(crate) const fn head(&self) -> L {
    self.head
  }

  unsafe fn expand(&mut self, additional: L, begin: L, new_len: L, value: T)
  where
    T: Clone,
  {
    // SAFETY: it is up to the caller to pass valid elements and enough allocated capacity
    let ptr = unsafe { self.data.as_ptr_mut().add(begin.usize()) };
    // SAFETY: it is up to the caller to pass valid elements and enough allocated capacity
    unsafe {
      slice::from_raw_parts_mut(ptr, additional.usize()).fill(value);
    }
    // SAFETY: it is up to the caller to pass valid elements and enough allocated capacity
    unsafe {
      self.data.set_len(new_len);
    }
  }

  fn prolong_back(&mut self, additional: L) -> crate::Result<ReserveRslt<L>> {
    reserve::<_, _, true>(additional, &mut self.data, &mut self.head)
  }

  fn prolong_front(&mut self, additional: L) -> crate::Result<ReserveRslt<L>> {
    reserve::<_, _, false>(additional, &mut self.data, &mut self.head)
  }

  fn slices_len<'iter>(iter: impl Iterator<Item = &'iter [T]>) -> crate::Result<L>
  where
    L: LinearStorageLen,
    T: 'iter,
  {
    let len = sum_slices_len(iter).map_err(|_err| CollectionsError::LinearStorageLenOverflow)?;
    L::from_usize(len)
  }
}

impl<L, T> Deque<L, T>
where
  L: LinearStorageLen,
  T: Copy,
{
  /// Iterates over the `others` slices, copies each element, and then appends
  /// them to this instance. `others` are traversed in-order.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_back(4);
  /// queue.extend_back_from_copyable_slices([&[2, 3][..]]);
  /// queue.extend_back_from_copyable_slices([&[0, 1][..], &[1][..]]);
  /// assert_eq!(queue.as_slices(), (&[4, 2, 3, 0, 1, 1][..], &[][..]));
  /// ```
  #[inline]
  pub fn extend_back_from_copyable_slices<'iter, I>(&mut self, others: I) -> crate::Result<L>
  where
    I: IntoIterator<Item = &'iter [T]>,
    I::IntoIter: Clone,
    T: 'iter,
  {
    let iter = others.into_iter();
    let others_len = Self::slices_len(iter.clone())?;
    let rr = self.prolong_back(others_len)?;
    let mut shift = rr.begin;
    for other in iter {
      // SAFETY: `self.head` points to valid memory
      let dst = unsafe { self.data.as_ptr_mut().add(shift.usize()) };
      // SAFETY: `dst` points to valid memory
      unsafe {
        ptr::copy_nonoverlapping(other.as_ptr(), dst, other.len());
      }
      shift = shift.wrapping_add(L::from_usize(other.len())?);
    }
    // SAFETY: is within bounds
    unsafe {
      self.data.set_len(self.data.len().wrapping_add(others_len));
    }
    Ok(others_len)
  }

  /// Iterates over the `others` slices, copies each element, and then prepends
  /// them to this instance. `others` are traversed in-order.
  ///
  /// ```rust
  /// let mut queue = wtx::collections::DequeU8::new();
  /// queue.push_front(4);
  /// queue.extend_front_from_copyable_slices([&[2, 3][..]]);
  /// queue.extend_front_from_copyable_slices([&[0, 1][..], &[1][..]]);
  /// assert_eq!(queue.as_slices(), (&[0, 1, 1, 2, 3, 4][..], &[][..]));
  /// ```
  #[inline]
  pub fn extend_front_from_copyable_slices<'iter, I>(&mut self, others: I) -> crate::Result<L>
  where
    I: IntoIterator<Item = &'iter [T]>,
    I::IntoIter: Clone,
    T: 'iter,
  {
    let iter = others.into_iter();
    let others_len = Self::slices_len(iter.clone())?;
    let rr = self.prolong_front(others_len)?;
    let mut shift = rr.begin;
    for other in iter {
      // SAFETY: `shift` points to newly allocated memory
      let dst = unsafe { self.data.as_ptr_mut().add(shift.usize()) };
      // SAFETY: `dst` points to valid memory
      unsafe {
        ptr::copy_nonoverlapping(other.as_ptr(), dst, other.len());
      }
      shift = shift.wrapping_add(L::from_usize(other.len())?);
    }
    // SAFETY: is within bounds
    unsafe {
      self.data.set_len(self.data.len().wrapping_add(others_len));
    }
    self.head = rr.begin;
    Ok(others_len)
  }
}

impl<L, T> Clone for Deque<L, T>
where
  L: LinearStorageLen,
  T: Clone,
{
  #[inline]
  #[track_caller]
  fn clone(&self) -> Self {
    let mut instance = Deque::new();
    if instance.extend_back_from_iter(self.iter().cloned()).is_err() {
      unlikely_unreachable();
    }
    instance
  }
}

impl<L, T> Debug for Deque<L, T>
where
  L: LinearStorageLen,
  T: Debug,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), core::fmt::Error> {
    let (front, back) = self.as_slices();
    f.debug_struct("Deque").field("front", &front).field("back", &back).finish()
  }
}

impl<L, T> Default for Deque<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl<L, T> Drop for Deque<L, T>
where
  L: LinearStorageLen,
{
  #[inline]
  fn drop(&mut self) {
    {
      let (front, back) = self.as_slices_mut();
      let _back_dropper = DropGuard::new(back, |local_back| {
        // SAFETY: `as_slices_mut` returns initialized elements
        unsafe {
          ptr::drop_in_place(local_back);
        }
      });
      let _front_dropper = DropGuard::new(front, |local_front| {
        // SAFETY: `as_slices_mut` returns initialized elements
        unsafe {
          ptr::drop_in_place(local_front);
        }
      });
    }

    // SAFETY: We have just manually dropped all valid elements.
    unsafe {
      self.data.set_len(L::ZERO);
    }
  }
}

struct ReserveRslt<L> {
  /// Starting index where the `additional` number of elements can be inserted.
  begin: L,
  /// The number os places the head must be shift.
  head_shift: L,
}

impl<L> ReserveRslt<L>
where
  L: LinearStorageLen,
{
  const fn new(begin: L, head_shift: L) -> Self {
    Self { begin, head_shift }
  }
}

#[inline(always)]
fn front_len<L>(cap: L, head: L, len: L) -> L
where
  L: LinearStorageLen,
{
  cap.wrapping_sub(head).min(len)
}

/// All wrapping structures must have at least 1 element.
///
/// A deque wraps when its logical end, `head + len`, reaches or passes the capacity.
#[inline(always)]
fn is_wrapping<L>(cap: L, head: L, len: L) -> bool
where
  L: LinearStorageLen,
{
  len > L::ZERO && len >= cap.wrapping_sub(head)
}

/// Allocates `additional` capacity for the contiguous insertion of back or front elements. This
/// also means that the free capacity of intersections is not considered.
#[inline(always)]
fn reserve<L, T, const IS_BACK: bool>(
  additional: L,
  data: &mut Vector<L, T>,
  head: &mut L,
) -> crate::Result<ReserveRslt<L>>
where
  L: LinearStorageLen,
{
  let len = data.len();
  let prev_cap = data.cap();
  data.reserve(additional).map_err(|_err| DequeueError::ReserveOverflow)?;
  let curr_cap = data.cap();
  let prev_head = prev_cap.min(*head);
  if len == L::ZERO {
    *head = L::ZERO;
    return Ok(if IS_BACK {
      ReserveRslt::new(L::ZERO, L::ZERO)
    } else {
      ReserveRslt::new(curr_cap.wrapping_sub(additional), L::ZERO)
    });
  }
  let prev_front_len = front_len(prev_cap, prev_head, len);
  let prev_back_len = len.wrapping_sub(prev_front_len);
  if is_wrapping(prev_cap, prev_head, len) {
    let free_slots = prev_cap.wrapping_sub(len);
    if free_slots >= additional {
      return Ok(if IS_BACK {
        ReserveRslt::new(prev_back_len, L::ZERO)
      } else {
        ReserveRslt::new(prev_head.wrapping_sub(additional), L::ZERO)
      });
    }
    let curr_head = curr_cap.wrapping_sub(prev_front_len);
    // SAFETY: `prev_head` is equal or less than the current capacity
    let src = unsafe { data.as_ptr_mut().add(prev_head.usize()) };
    // SAFETY: `curr_head` is equal or less than the current capacity
    let dst = unsafe { data.as_ptr_mut().add(curr_head.usize()) };
    // SAFETY: memory has been allocated
    unsafe {
      ptr::copy(src, dst, prev_front_len.usize());
    }
    *head = curr_head;
    Ok(if IS_BACK {
      ReserveRslt::new(prev_back_len, L::ZERO)
    } else {
      ReserveRslt::new(curr_head.saturating_sub(additional), curr_cap.wrapping_sub(prev_cap))
    })
  } else {
    let left_free = prev_head;
    let right_free = curr_cap.wrapping_sub(prev_head).wrapping_sub(len);
    if IS_BACK {
      if right_free >= additional {
        return Ok(ReserveRslt::new(prev_head.wrapping_add(len), L::ZERO));
      }
      if right_free == L::ZERO && left_free >= additional {
        return Ok(ReserveRslt::new(L::ZERO, L::ZERO));
      }
      // SAFETY: `prev_head` is equal or less than the current capacity
      let src = unsafe { data.as_ptr_mut().add(prev_head.usize()) };
      // SAFETY: memory has been allocated
      unsafe {
        ptr::copy(src, data.as_ptr_mut(), len.usize());
      }
      *head = L::ZERO;
      Ok(ReserveRslt::new(len, L::ZERO))
    } else {
      if left_free >= additional {
        return Ok(ReserveRslt::new(prev_head.wrapping_sub(additional), L::ZERO));
      }
      if left_free == L::ZERO && right_free >= additional {
        return Ok(ReserveRslt::new(curr_cap.wrapping_sub(additional), L::ZERO));
      }
      let curr_head = curr_cap.wrapping_sub(len);
      // SAFETY: `prev_head` is equal or less than the current capacity
      let src = unsafe { data.as_ptr_mut().add(prev_head.usize()) };
      // SAFETY: `curr_head` is equal or less than the current capacity
      let dst = unsafe { data.as_ptr_mut().add(curr_head.usize()) };
      // SAFETY: memory has been allocated
      unsafe {
        ptr::copy(src, dst, len.usize());
      }
      *head = curr_head;
      Ok(ReserveRslt::new(curr_head.wrapping_sub(additional), right_free))
    }
  }
}

fn wrap_add_idx<L>(bound: L, idx: L, offset: L) -> L
where
  L: LinearStorageLen,
{
  let remaining = bound.wrapping_sub(idx);
  if offset < remaining { idx.wrapping_add(offset) } else { offset.wrapping_sub(remaining) }
}

fn wrap_sub_idx<L>(bound: L, idx: L, offset: L) -> L
where
  L: LinearStorageLen,
{
  if offset <= idx {
    idx.wrapping_sub(offset)
  } else {
    bound.wrapping_sub(offset.wrapping_sub(idx))
  }
}
