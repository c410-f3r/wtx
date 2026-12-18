use crate::{
  calendar::{Datetime, Utc},
  collections::DynStrU8,
  fixed_decimal::IPpm32,
};
use rust_decimal::Decimal;

/// Cell data
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CellData {
  /// Boolean
  Boolean(bool),
  /// Currency,
  Currency(Decimal),
  /// Date or Time
  Datetime(Datetime<Utc>),
  /// Empty cell
  #[default]
  Empty,
  /// Float
  Float(f64),
  /// Percentage
  Percentage(IPpm32),
  /// String
  String(DynStrU8<20>),
  /// Unknown
  Unknown,
}
