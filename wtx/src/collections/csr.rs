use crate::collections::{LinearStorageLen, Vector};
use core::{hint::cold_path, range::Range};

/// [`Csr`] with a capacity limited by `u8`.
pub type CsrU8<CD, RD> = Csr<CD, u8, RD>;
/// [`Csr`] with a capacity limited by `u16`.
pub type CsrU16<CD, RD> = Csr<CD, u16, RD>;
/// [`Csr`] with a capacity limited by `u32`.
pub type CsrU32<CD, RD> = Csr<CD, u32, RD>;
/// [`Csr`] with a capacity limited by `usize`.
pub type CsrUsize<CD, RD> = Csr<CD, usize, RD>;

/// [`CsrRowBuilder`] with a capacity limited by `u8`.
pub type CsrRowBuilderU8<'csr, CD, RD> = CsrRowBuilder<'csr, CD, u8, RD>;
/// [`CsrRowBuilder`] with a capacity limited by `u16`.
pub type CsrRowBuilderU16<'csr, CD, RD> = CsrRowBuilder<'csr, CD, u16, RD>;
/// [`CsrRowBuilder`] with a capacity limited by `u32`.
pub type CsrRowBuilderU32<'csr, CD, RD> = CsrRowBuilder<'csr, CD, u32, RD>;
/// [`CsrRowBuilder`] with a capacity limited by `usize`.
pub type CsrRowBuilderUsize<'csr, CD, RD> = CsrRowBuilder<'csr, CD, usize, RD>;

/// Errors of [Csr].
#[derive(Clone, Copy, Debug)]
pub enum CsrError {
  #[doc = doc_reserve_overflow!()]
  CapacityOverflow,
  /// When constructing a row, columns must be provided in ascending order.
  NonAscendingColumnInLineBuilder,
}

/// Parameters of a single column.
#[derive(Clone, Debug)]
pub struct ColumnParams<CD, L> {
  /// Data associated with the column.
  pub data: CD,
  /// Index of the column.
  pub index: L,
}

/// Compressed Sparse Row.
#[derive(Clone, Debug)]
pub struct Csr<CD, L, RD>
where
  L: LinearStorageLen,
{
  columns_params: Vector<L, ColumnParams<CD, L>>,
  rows_params: Vector<L, RowParams<L, RD>>,
}

impl<CD, L, RD> Csr<CD, L, RD>
where
  L: LinearStorageLen,
{
  /// New empty instance
  #[inline]
  pub const fn new() -> Self {
    Self { columns_params: Vector::new(), rows_params: Vector::new() }
  }

  /// Number of columns
  #[inline]
  pub fn columns(&self) -> L {
    self.rows_params.last().map_or(L::ZERO, |el| el.max_columns_len)
  }

  /// Returns the data of a given coordinate, if any.
  #[inline]
  pub fn get(&self, row_idx: L, column_idx: L) -> Option<&CD> {
    let row_range = self.row_range(row_idx)?;
    // SAFETY: Constructors always make indices point to valid references
    let row_columns_params = unsafe { self.columns_params.get(row_range).unwrap_unchecked() };
    if let Ok(idx) = row_columns_params.binary_search_by(|el| el.index.cmp(&column_idx)) {
      // SAFETY: A column position is always associated with a data position
      return Some(unsafe { &row_columns_params.get(idx).unwrap_unchecked().data });
    }
    None
  }

  /// Appends rows without column data.
  #[inline]
  pub fn push_empty_rows(&mut self, data: impl IntoIterator<Item = RD>) -> crate::Result<()> {
    let (max_columns_len, offset) = self
      .rows_params
      .last()
      .map_or((L::ZERO, L::ZERO), |elem| (elem.max_columns_len, elem.offset));
    for row_data in data {
      self.rows_params.push(RowParams { data: row_data, max_columns_len, offset })?;
    }
    Ok(())
  }

  /// See [`CsrRowBuilder`].
  #[inline]
  pub fn row_builder(&mut self, row_data: RD) -> crate::Result<CsrRowBuilder<'_, CD, L, RD>> {
    self.rows_params.reserve(L::ONE)?;
    let initial_columns_params_len = self.columns_params.len();
    Ok(CsrRowBuilder {
      csr: self,
      initial_columns_params_len,
      inserted_columns: L::ZERO,
      last_column_idx: L::ZERO,
      row_data: Some(row_data),
    })
  }

  /// Number of rows
  #[inline]
  pub fn rows(&self) -> L {
    self.rows_params.len()
  }

  /// Iterates over [`Csr`] rows
  #[inline]
  pub const fn rows_iter(&self) -> CsrRowIter<'_, CD, L, RD> {
    CsrRowIter { columns_params_prev: L::ZERO, csr: self, row_idx: L::ZERO }
  }

  /// Truncates the number of rows to `len`.
  #[inline]
  pub fn truncate(&mut self, len: L) {
    if len >= self.rows() {
      return;
    }
    let offset = if len == L::ZERO {
      L::ZERO
    } else {
      self.rows_params.get(len.usize().wrapping_sub(1)).map_or(L::ZERO, |el| el.offset)
    };
    self.columns_params.truncate(offset);
    self.rows_params.truncate(len);
  }

  #[inline(always)]
  fn row_range(&self, row_idx: L) -> Option<Range<usize>> {
    match self.rows_params.get(..=row_idx.usize()) {
      Some([.., begin, end]) => Some((begin.offset.usize()..end.offset.usize()).into()),
      Some([end]) => Some((0..end.offset.usize()).into()),
      _ => {
        cold_path();
        None
      }
    }
  }
}

impl<CD, L, RD> Default for Csr<CD, L, RD>
where
  L: LinearStorageLen,
{
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

/// Pushes data into a row that is finished when dropped.
#[derive(Debug)]
pub struct CsrRowBuilder<'csr, CD, L, RD>
where
  L: LinearStorageLen,
{
  csr: &'csr mut Csr<CD, L, RD>,
  initial_columns_params_len: L,
  inserted_columns: L,
  last_column_idx: L,
  row_data: Option<RD>,
}

impl<CD, L, RD> CsrRowBuilder<'_, CD, L, RD>
where
  L: LinearStorageLen,
{
  /// Cancels the current row, removing any pushed data.
  #[inline]
  pub fn cancel(mut self) {
    self.row_data = None;
    self.csr.columns_params.truncate(self.initial_columns_params_len);
  }

  /// Pushes `data` into the current row that is being constructed.
  #[inline]
  pub fn push(&mut self, column_idx: L, data: CD) -> crate::Result<()> {
    if self.inserted_columns > L::ZERO && column_idx <= self.last_column_idx {
      cold_path();
      return Err(CsrError::NonAscendingColumnInLineBuilder.into());
    }
    if self.csr.columns_params.remaining_capacity_max() == L::ZERO {
      cold_path();
      return Err(CsrError::CapacityOverflow.into());
    }
    if column_idx.checked_add(L::ONE).is_none() {
      cold_path();
      return Err(CsrError::CapacityOverflow.into());
    }
    self.csr.columns_params.push(ColumnParams { data, index: column_idx })?;
    self.inserted_columns = self.inserted_columns.wrapping_add(L::ONE);
    self.last_column_idx = column_idx;
    Ok(())
  }
}

impl<CD, L, RD> Drop for CsrRowBuilder<'_, CD, L, RD>
where
  L: LinearStorageLen,
{
  #[inline]
  fn drop(&mut self) {
    let Some(row_data) = self.row_data.take() else {
      self.csr.columns_params.truncate(self.initial_columns_params_len);
      return;
    };
    let (max_columns_len, offset) = self
      .csr
      .rows_params
      .last()
      .map_or((L::ZERO, L::ZERO), |elem| (elem.max_columns_len, elem.offset));
    let row_columns_len = if self.inserted_columns == L::ZERO {
      L::ZERO
    } else {
      self.last_column_idx.saturating_add(L::ONE)
    };
    let rslt = self.csr.rows_params.push(RowParams {
      data: row_data,
      max_columns_len: max_columns_len.max(row_columns_len),
      offset: offset.wrapping_add(self.inserted_columns),
    });
    // Will never fail because the only constructor of this type always reserves capacity.
    debug_assert!(rslt.is_ok());
  }
}

/// A [`Csr`] row
#[derive(Debug)]
pub struct CsrRow<'csr, CD, L, RD> {
  columns_params: &'csr [ColumnParams<CD, L>],
  row_data: &'csr RD,
}

impl<'csr, CD, L, RD> CsrRow<'csr, CD, L, RD>
where
  L: LinearStorageLen,
{
  /// All columns parameters contained in this row.
  #[inline]
  pub const fn columns_params(&self) -> &'csr [ColumnParams<CD, L>] {
    self.columns_params
  }

  /// Returns the data of a given column, if any.
  #[inline]
  pub fn get(&self, column_idx: L) -> Option<&'csr CD> {
    if let Ok(idx) = self.columns_params.binary_search_by(|el| el.index.cmp(&column_idx)) {
      // SAFETY: A column position is always associated with a data position
      return Some(unsafe { &self.columns_params.get(idx).unwrap_unchecked().data });
    }
    None
  }

  /// Iterates over the data that composes this row.
  #[inline]
  pub fn iter(&self) -> impl Iterator<Item = (L, &'csr CD)> {
    self.columns_params.iter().map(|el| (el.index, &el.data))
  }

  /// The single data associated with this row
  #[inline]
  pub const fn row_data(&self) -> &'csr RD {
    self.row_data
  }
}

/// Iterates over [`Csr`] rows
#[derive(Debug)]
pub struct CsrRowIter<'csr, CD, L, RD>
where
  L: LinearStorageLen,
{
  columns_params_prev: L,
  csr: &'csr Csr<CD, L, RD>,
  row_idx: L,
}

impl<'csr, CD, L, RD> Iterator for CsrRowIter<'csr, CD, L, RD>
where
  L: LinearStorageLen,
{
  type Item = CsrRow<'csr, CD, L, RD>;

  #[inline]
  fn next(&mut self) -> Option<Self::Item> {
    let row_params = self.csr.rows_params.get(self.row_idx.usize())?;
    self.row_idx = self.row_idx.wrapping_add(L::ONE);
    let row_range: Range<usize> =
      (self.columns_params_prev.usize()..row_params.offset.usize()).into();
    self.columns_params_prev = row_params.offset;
    // SAFETY: Constructors always make indices point to valid references
    let columns_params = unsafe { self.csr.columns_params.get(row_range).unwrap_unchecked() };
    Some(CsrRow { columns_params, row_data: &row_params.data })
  }
}

#[derive(Clone, Debug)]
struct RowParams<L, RD> {
  data: RD,
  // Maximum number of columns up to this row
  max_columns_len: L,
  offset: L,
}

#[cfg(test)]
mod tests {
  use crate::collections::CsrU8;

  #[test]
  fn get() {
    let mut csr = CsrU8::new();
    {
      let mut builder = csr.row_builder(1).unwrap();
      builder.push(0, "a").unwrap();
      builder.push(2, "b").unwrap();
    }
    {
      let mut builder = csr.row_builder(2).unwrap();
      builder.push(1, "c").unwrap();
      builder.push(3, "d").unwrap();
    }

    {
      assert_eq!(csr.get(0, 0), Some(&"a"));
      assert_eq!(csr.get(0, 1), None);
      assert_eq!(csr.get(0, 2), Some(&"b"));
      assert_eq!(csr.get(0, 3), None);
    }
    {
      assert_eq!(csr.get(1, 0), None);
      assert_eq!(csr.get(1, 1), Some(&"c"));
      assert_eq!(csr.get(1, 2), None);
      assert_eq!(csr.get(1, 3), Some(&"d"));
    }
    assert_eq!(csr.get(2, 0), None);
  }

  #[test]
  fn iter() {
    let mut csr = CsrU8::new();
    {
      let mut builder = csr.row_builder(1).unwrap();
      builder.push(1, 10).unwrap();
      builder.push(4, 20).unwrap();
    }
    {
      let mut _builder = csr.row_builder(2).unwrap();
    }
    {
      let mut builder = csr.row_builder(3).unwrap();
      builder.push(0, 30).unwrap();
    }

    let mut rows = csr.rows_iter();
    {
      let row = rows.next().unwrap();
      let mut iter = row.iter();
      assert_eq!(iter.next().unwrap(), (1, &10));
      assert_eq!(iter.next().unwrap(), (4, &20));
      assert_eq!(iter.next(), None);
    }
    assert_eq!(rows.next().unwrap().columns_params().len(), 0);
    {
      let row = rows.next().unwrap();
      let mut iter = row.iter();
      assert_eq!(iter.next().unwrap(), (0, &30));
      assert_eq!(iter.next(), None);
    }
    assert!(rows.next().is_none());
  }
}
