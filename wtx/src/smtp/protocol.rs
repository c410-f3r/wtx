pub(crate) mod ehlo;
pub(crate) mod reply;

pub(crate) const MAX_LINE_LEN: u16 = 512;

pub(crate) type LinesRange = crate::collections::DynVectorU8<core::range::Range<u16>, 8>;

#[derive(Clone, Copy, Debug)]
pub(crate) struct LinesStr<'bytes, 'lr> {
  bytes: &'bytes [u8],
  lines_range: &'lr LinesRange,
}

impl<'bytes, 'lr> LinesStr<'bytes, 'lr> {
  /// # Safety
  ///
  /// `bytes` must be ASCII and `lines_range` must point to valid ranges of `bytes`.
  pub(crate) const unsafe fn new(bytes: &'bytes [u8], lines_range: &'lr LinesRange) -> Self {
    Self { bytes, lines_range }
  }
}

impl<'bytes, 'lr> IntoIterator for LinesStr<'bytes, 'lr> {
  type Item = &'bytes str;
  type IntoIter = LinesStrIter<'bytes, 'lr>;

  fn into_iter(self) -> Self::IntoIter {
    LinesStrIter { bytes: self.bytes, idx: 0, lines_range: self.lines_range }
  }
}

impl<'bytes, 'lr> IntoIterator for &LinesStr<'bytes, 'lr> {
  type Item = &'bytes str;
  type IntoIter = LinesStrIter<'bytes, 'lr>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    LinesStrIter { bytes: self.bytes, idx: 0, lines_range: self.lines_range }
  }
}

#[derive(Debug)]
pub(crate) struct LinesStrIter<'bytes, 'lr> {
  bytes: &'bytes [u8],
  idx: u16,
  lines_range: &'lr LinesRange,
}

impl<'bytes> Iterator for LinesStrIter<'bytes, '_> {
  type Item = &'bytes str;

  #[inline]
  fn next(&mut self) -> Option<Self::Item> {
    let range = self.lines_range.get(usize::from(self.idx))?;
    self.idx = self.idx.wrapping_add(1);
    // SAFETY: Up to the caller
    let slice = unsafe {
      self.bytes.get(usize::from(range.start)..usize::from(range.end)).unwrap_unchecked()
    };
    // SAFETY: Up to the caller
    Some(unsafe { core::str::from_utf8_unchecked(slice) })
  }
}
