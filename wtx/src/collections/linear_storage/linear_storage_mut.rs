use crate::{
  collections::{
    CollectionsError, ExpansionTy, LinearStorageLen as _,
    linear_storage::{LinearStorage, linear_storage_slice::LinearStorageSlice},
  },
  misc::{Lease, sum_len},
  num::{Num as _, WrappingNum as _},
};
use core::{
  hint::cold_path,
  mem::{DropGuard, MaybeUninit},
  ptr, slice,
};

/// Mutable version of [`LinearStorage`].
pub(crate) trait LinearStorageMut<T>: LinearStorage<T> {
  // ***** REQUIRED *****

  /// Returns a mutable raw pointer to the underlying data buffer.
  fn as_ptr_mut(&mut self) -> *mut T;

  /// Reserves capacity for at least `additional` more elements.
  fn reserve(&mut self, additional: Self::Len) -> crate::Result<()>;

  /// Reserves exactly `additional` more elements of capacity.
  fn reserve_exact(&mut self, additional: Self::Len) -> crate::Result<()>;

  /// Sets the length of the collection without any checks.
  ///
  /// # Safety
  ///
  /// The underlying collection must `new_len` initialized elements.
  unsafe fn set_len(&mut self, new_len: Self::Len);

  // ***** PROVIDED *****

  /// Creates a new instance filled with `len` clones of `value`.
  #[inline]
  fn from_cloneable_elem(len: Self::Len, value: T) -> crate::Result<Self>
  where
    T: Clone,
    Self: Default,
  {
    let mut this = Self::default();
    this.expand(ExpansionTy::Len(len), value)?;
    Ok(this)
  }

  /// Creates a new instance by cloning all units from the given slice.
  #[inline]
  fn from_cloneable_slice(slice: &Self::Slice) -> crate::Result<Self>
  where
    T: Clone,
    <Self::Slice as LinearStorageSlice>::Unit: Clone,
    Self: Default,
  {
    let mut this = Self::default();
    this.extend_from_cloneable_slice(slice)?;
    Ok(this)
  }

  /// Creates a new instance by copying all data from the given slice.
  #[inline]
  fn from_copyable_slice(slice: &Self::Slice) -> crate::Result<Self>
  where
    T: Copy,
    Self: Default,
  {
    let mut this = Self::default();
    this.extend_from_copyable_slice(slice)?;
    Ok(this)
  }

  /// Creates a new instance by pushing each unit yielded by the iterator.
  #[inline]
  fn from_iterator(
    iter: impl IntoIterator<Item = <Self::Slice as LinearStorageSlice>::Unit>,
  ) -> crate::Result<Self>
  where
    Self: Default,
  {
    let mut this = Self::default();
    for elem in iter {
      this.push(elem)?;
    }
    Ok(this)
  }

  /// Returns a mutable reference to the underlying slice.
  #[inline]
  fn as_slice_mut(&mut self) -> &mut Self::Slice {
    // SAFETY: it is assumed that implementations ensured `self.len()` initialized elements
    unsafe { Self::Slice::from_raw_parts_mut(self.as_ptr_mut(), self.len().usize()) }
  }

  /// Removes all elements from the collection.
  #[inline]
  fn clear(&mut self) {
    let _rslt = Self::Slice::truncate(self, Self::Len::ZERO);
  }

  /// Expands the collection by filling new slots with clones of `value`.
  #[inline]
  fn expand(&mut self, et: ExpansionTy<Self::Len>, value: T) -> crate::Result<()>
  where
    T: Clone,
  {
    let len = self.len();
    let Some((additional, new_len)) = et.params(len) else {
      return Ok(());
    };
    self.reserve(additional)?;
    let (_, unfilled) = self.split_at_spare_mut();
    let Some(elem) = unfilled.get_mut(..additional.usize()) else {
      return Ok(());
    };
    let inner = (elem.as_mut_ptr().cast::<T>(), 0usize);
    let mut guard = DropGuard::new(inner, |(ptr, initialized)| {
      if initialized > 0 {
        // SAFETY: the first `initialized` elements were successfully written by `expand`.
        unsafe {
          ptr::drop_in_place(ptr::slice_from_raw_parts_mut(ptr, initialized));
        }
      }
    });
    for slot in elem {
      let _ = slot.write(value.clone());
      guard.1 = guard.1.wrapping_add(1);
    }
    let _ = DropGuard::dismiss(guard);
    // SAFETY: elements have been initialized
    unsafe {
      self.set_len(new_len);
    }
    Ok(())
  }

  /// Appends all units from the given slice by cloning each one.
  #[inline]
  fn extend_from_cloneable_slice(&mut self, other: &Self::Slice) -> crate::Result<()>
  where
    T: Clone,
    <Self::Slice as LinearStorageSlice>::Unit: Clone,
  {
    for elem in other.units() {
      self.push(elem.clone())?;
    }
    Ok(())
  }

  /// Appends all data from the given slice using a copy operation.
  #[inline]
  fn extend_from_copyable_slice(&mut self, other: &Self::Slice) -> crate::Result<()>
  where
    T: Copy,
  {
    let _ = self.extend_from_copyable_slices([other])?;
    Ok(())
  }

  /// Appends data from multiple copyable slices, returning the total number of elements added.
  #[inline]
  fn extend_from_copyable_slices<E, I>(&mut self, others: I) -> crate::Result<Self::Len>
  where
    E: Lease<Self::Slice>,
    I: IntoIterator<Item = E>,
    I::IntoIter: Clone,
    T: Copy,
  {
    let iter = others.into_iter();
    let others_len_usize = sum_len(iter.clone().map(|elem| elem.lease().data().len()))
      .map_err(|_err| CollectionsError::LinearStorageLenOverflow)?;
    let others_len = Self::Len::from_usize(others_len_usize)?;
    self.reserve(others_len)?;
    let mut this_len = self.len();
    for other in iter {
      let other_len_usize = other.lease().data().len();
      // SAFETY: there are allocated elements until `iter_len`
      let dst = unsafe { self.as_ptr_mut().add(this_len.usize()) };
      // SAFETY: both distinct elements have the same length
      unsafe {
        ptr::copy_nonoverlapping(other.lease().data().as_ptr(), dst, other_len_usize);
      }
      // The initial check makes this conversion infallible
      this_len = this_len.wrapping_add(Self::Len::from_usize(other_len_usize).unwrap_or_default());
    }
    // SAFETY: everything until `total_len` has been copied from `others`
    unsafe {
      self.set_len(this_len);
    }
    Ok(others_len)
  }

  /// Appends each unit yielded by the iterator to the collection.
  #[inline]
  fn extend_from_iter(
    &mut self,
    iter: impl IntoIterator<Item = <Self::Slice as LinearStorageSlice>::Unit>,
  ) -> crate::Result<()> {
    for elem in iter {
      self.push(elem)?;
    }
    Ok(())
  }

  /// Inserts an element at position index within the instance, shifting all elements after it to
  /// the right.
  #[inline]
  fn insert(&mut self, err: crate::Error, idx: Self::Len, elem: T) -> crate::Result<()> {
    let len = self.len();
    let idx_usize = idx.usize();
    let len_usize = len.usize();
    if idx_usize > len_usize {
      cold_path();
      return Err(err);
    }
    self.reserve(Self::Len::ONE)?;
    // SAFETY: top-level check ensures bounds
    let ptr = unsafe { self.as_ptr_mut().add(idx_usize) };
    if idx_usize < len_usize {
      // SAFETY: top-level check ensures bounds
      let diff = unsafe { len_usize.unchecked_sub(idx_usize) };
      // SAFETY: `reserve` allocated one more element
      let dst = unsafe { ptr.add(1) };
      // SAFETY: up to the other elements
      unsafe {
        ptr::copy(ptr, dst, diff);
      }
    }
    // SAFETY: write it in, overwriting the first copy of the `index`th element
    unsafe {
      ptr::write(ptr, elem);
    }
    // SAFETY: `reserve` already handled memory capacity
    unsafe {
      let new_len = len.wrapping_add(Self::Len::ONE);
      self.set_len(new_len);
    }
    Ok(())
  }

  /// Appends a single logical unit to the end of the collection.
  #[inline]
  fn push(&mut self, elem: <Self::Slice as LinearStorageSlice>::Unit) -> crate::Result<()> {
    let data = Self::Slice::data_from_unit(elem);
    let elem_len = Self::Len::from_usize(data.len())?;
    self.reserve(elem_len)?;
    let this_len = self.len();
    for (idx, local_data) in data.enumerate() {
      let count = this_len.usize().wrapping_add(idx);
      // SAFETY: memory has been allocated and it is up to the implementation to provide a
      //         valid iterator length
      let dst = unsafe { self.as_ptr_mut().add(count) };
      // SAFETY: it is up to the implementation to provide a valid iterator length
      unsafe {
        ptr::write(dst, local_data);
      }
    }
    let new_len = this_len.wrapping_add(elem_len);
    // SAFETY: memory has been allocated and filled up until `new_len`
    unsafe {
      self.set_len(new_len);
    }
    Ok(())
  }

  #[inline]
  fn split_at_spare_mut(&mut self) -> (&mut [T], &mut [MaybeUninit<T>]) {
    let cap = self.cap();
    let len = self.len();
    let ptr = self.as_ptr_mut();
    // SAFETY: `len` is guarantee to have allocated elements
    let all = unsafe { slice::from_raw_parts_mut(ptr.cast(), cap.usize()) };
    // SAFETY: `cap` is always greater than or equal to `len`
    let (init, uninit) = unsafe { all.split_at_mut_unchecked(len.usize()) };
    // SAFETY: everything up to `len` is initialized
    unsafe { (init.assume_init_mut(), uninit) }
  }
}
