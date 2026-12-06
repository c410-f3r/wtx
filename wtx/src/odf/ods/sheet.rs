use crate::{
  collections::CsrU32,
  odf::ods::{CellData, OdsStr},
};

/// Ods sheet
#[derive(Debug)]
pub struct Sheet {
  /// Sparse matrix that contains ODS data
  pub csr: CsrU32<CellData, ()>,
  /// Visible
  pub is_visible: bool,
  /// Name
  pub name: Option<OdsStr>,
}

impl Sheet {
  /// Shortcut
  #[inline]
  pub const fn new(csr: CsrU32<CellData, ()>, is_visible: bool, name: Option<OdsStr>) -> Self {
    Self { csr, is_visible, name }
  }
}
