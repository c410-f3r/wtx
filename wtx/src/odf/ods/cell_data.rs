use crate::{
  calendar::{Datetime, Utc},
  fixed_decimal::Id64_9,
  odf::ods::OdsStr,
};

/// Cell data
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CellData {
  /// Boolean
  Boolean(bool),
  /// Currency,
  Currency(Id64_9),
  /// Date or Time
  Datetime(Datetime<Utc>),
  /// Empty cell
  #[default]
  Empty,
  /// Float
  Float(f64),
  /// Percentage
  Percentage(Id64_9),
  /// String
  String(OdsStr),
  /// Unknown
  Unknown,
}
