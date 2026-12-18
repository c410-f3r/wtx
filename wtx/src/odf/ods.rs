//! Open Document Spreadsheets

#![expect(clippy::wildcard_enum_match_arm, reason = "too many variants")]

mod cell_data;
mod ods_error;
mod sheet;
#[cfg(test)]
mod tests;

use crate::{
  calendar::{CalendarToken, Date, Datetime, Time, Utc},
  collections::{CsrRowBuilderU32, CsrU32, DynStrU8, DynVectorU8, VectorUsize},
  fixed_decimal::IPpm32,
};
use alloc::{borrow::Cow, vec::Vec};
pub use cell_data::CellData;
pub use ods_error::OdsError;
use quick_xml::{
  Reader, XmlVersion,
  escape::{resolve_predefined_entity, unescape},
  events::{BytesStart, Event},
  name::QName,
};
use rust_decimal::Decimal;
pub use sheet::Sheet;
use std::io::{BufReader, Read, Seek};
use zip::read::{ZipArchive, ZipFile};

/// Maximum number of rows
const MAX_ROWS: u32 = 1_048_576;
/// Maximum number of columns
const MAX_COLUMNS: u32 = 16_384;
/// MIME type of an ODS file
const MIME: &str = "application/vnd.oasis.opendocument.spreadsheet";

type OdsStr = DynStrU8<20>;

/// An `OpenDocument` Spreadsheet document parser
#[derive(Debug)]
pub struct Ods {
  defined_names: DynVectorU8<(OdsStr, OdsStr), 1>,
  sheets: DynVectorU8<Sheet, 1>,
}

impl Ods {
  /// New instance that decompress and parses the ODS contents of `reader` using `buffer` as a temporary
  /// helper.
  #[inline]
  pub fn from_compressed<R>(buffer: &mut VectorUsize<u8>, reader: R) -> crate::Result<Self>
  where
    R: Read + Seek,
  {
    let mut zip_archive = ZipArchive::new(reader)?;
    manage_mime(&mut zip_archive)?;
    let rslt = buffer.to_vec_mut(|elem| {
      manage_password(elem, &mut zip_archive)?;
      parse(elem, zip_archive)
    });
    buffer.clear();
    rslt
  }

  /// New instance from raw parameters.
  #[inline]
  pub const fn new(
    defined_names: DynVectorU8<(OdsStr, OdsStr), 1>,
    sheets: DynVectorU8<Sheet, 1>,
  ) -> Self {
    Self { defined_names, sheets }
  }

  /// List of objects that point to other things
  #[inline]
  pub fn defined_names(&self) -> &[(OdsStr, OdsStr)] {
    &self.defined_names
  }

  /// Gets a [`Sheet`] by its index, if any.
  #[inline]
  pub fn sheet_by_idx(&self, idx: usize) -> crate::Result<&Sheet> {
    let Some(elem) = self.sheets.get(idx) else {
      return Err(OdsError::UnknownSheetIdx(idx).into());
    };
    Ok(elem)
  }

  /// Gets a [`Sheet`] by its name, if any.
  #[inline]
  pub fn sheet_by_name(&self, name: &str) -> crate::Result<&Sheet> {
    let Some(elem) = self.sheets.iter().find(|el| el.name.as_deref() == Some(name)) else {
      return Err(OdsError::UnknownSheetName(name.try_into()?).into());
    };
    Ok(elem)
  }

  /// All ODS sheets
  #[inline]
  pub fn sheets(&self) -> &[Sheet] {
    &self.sheets
  }
}

fn check_repeated_column(data: &CellData, repeats: u32) -> crate::Result<()> {
  if repeats > 1 && data != &CellData::Empty {
    return Err(OdsError::UnsupportedRepeatedColumn.into());
  }
  Ok(())
}

fn check_repeated_row(has_data: bool, repeats: u32) -> crate::Result<()> {
  if repeats > 1 && has_data {
    return Err(OdsError::UnsupportedRepeatedRow.into());
  }
  Ok(())
}

fn decode(value: &str) -> Cow<'_, str> {
  unescape(value).unwrap_or(Cow::Borrowed(value))
}

fn has_qname<'hs>(haystack: impl IntoIterator<Item = &'hs str>, needle: QName<'_>) -> bool {
  haystack.into_iter().any(|el| el == needle.0)
}

fn manage_mime<R>(zip_archive: &mut ZipArchive<R>) -> crate::Result<()>
where
  R: Read + Seek,
{
  let mut zip_file = zip_archive.by_name("mimetype")?;
  let mut array = [0u8; MIME.len()];
  zip_file.read_exact(&mut array)?;
  if array != MIME.as_bytes() {
    return Err(OdsError::InvalidMime.into());
  }
  Ok(())
}

fn manage_password<R>(buffer: &mut Vec<u8>, zip: &mut ZipArchive<R>) -> crate::Result<()>
where
  R: Read + Seek,
{
  let zip_file = zip.by_name("META-INF/manifest.xml")?;
  let mut reader = Reader::from_reader(BufReader::new(zip_file));
  let config = reader.config_mut();
  config.check_comments = false;
  config.check_end_names = false;
  config.expand_empty_elements = true;
  config.trim_text(false);
  loop {
    buffer.clear();
    match reader.read_event_into(buffer)? {
      Event::Eof => break,
      Event::Start(outer) if has_qname(["manifest:file-entry"], outer.name()) => loop {
        buffer.clear();
        match reader.read_event_into(buffer)? {
          Event::Start(inner) if has_qname(["manifest:encryption-data"], inner.name()) => {
            return Err(OdsError::ProtectedOds.into());
          }
          Event::Eof => break,
          _ => {}
        }
      },
      _ => {}
    }
  }
  Ok(())
}

fn parse<R>(buffer: &mut Vec<u8>, mut zip_archive: ZipArchive<R>) -> crate::Result<Ods>
where
  R: Read + Seek,
{
  let zip_file = zip_archive.by_name("content.xml")?;
  let mut reader = Reader::from_reader(BufReader::new(zip_file));
  let config = reader.config_mut();
  config.check_comments = false;
  config.check_end_names = false;
  config.expand_empty_elements = true;
  config.trim_text(false);
  let mut defined_names = DynVectorU8::new();
  let mut sheets = DynVectorU8::new();
  let mut style_name: Option<OdsStr> = None;
  let mut styles = DynVectorU8::<(OdsStr, bool), 1>::new();
  loop {
    buffer.clear();
    match reader.read_event_into(buffer)? {
      Event::End(bs) if has_qname(["style:style"], bs.name()) => {
        style_name = None;
      }
      Event::Eof => break,
      Event::Start(bs) => match bs.name().0 {
        "table:named-expressions" => {
          defined_names = parse_named_expressions(buffer, &mut reader)?;
        }
        "style:style" => {
          style_name = match bs.try_get_attribute("style:name")? {
            Some(attr) => Some(decode(attr.value.as_ref()).as_ref().try_into()?),
            None => None,
          };
        }
        "table:table" => {
          let is_visible = match bs.try_get_attribute("table:style-name")? {
            Some(attr) => {
              let name = decode(attr.value.as_ref());
              styles.iter().find_map(|el| (el.0 == name.as_ref()).then_some(el.1)).unwrap_or(true)
            }
            None => true,
          };
          let sheet_name = if let Some(attr) = bs.try_get_attribute("table:name")? {
            Some(decode(attr.value.as_ref()).as_ref().try_into()?)
          } else {
            None
          };
          sheets.push(Sheet {
            csr: parse_table(buffer, &mut reader)?,
            is_visible,
            name: sheet_name,
          })?;
        }
        "style:table-properties" => {
          if let Some(name) = &style_name {
            let is_visible = match bs.try_get_attribute("table:display")? {
              Some(attr) => parse_boolean(attr.value.as_ref()),
              None => true,
            };
            styles.push((name.clone(), is_visible))?;
          }
        }
        _ => {}
      },
      _ => {}
    }
  }
  Ok(Ods { defined_names, sheets })
}

fn parse_boolean(value: &str) -> bool {
  value.eq_ignore_ascii_case("true") || value == "1"
}

/// Converts table-cell attributes into a `Data`
///
/// ODF 1.2-19.385
fn parse_cell_attributes(bytes_start: &BytesStart<'_>) -> crate::Result<CellData> {
  let mut boolean_opt = None;
  let mut datetime_opt = None;
  let mut string_opt = None;
  let mut value_opt = None;
  let mut value_ty_opt = None;
  for attr_rslt in bytes_start.attributes() {
    let attr = attr_rslt?;
    match attr.key.0 {
      "office:boolean-value" => boolean_opt = Some(attr.value),
      "office:date-value" => datetime_opt = Some(attr.value),
      "office:string-value" => string_opt = Some(attr.value),
      "office:value" => value_opt = Some(attr.value),
      "office:value-type" => value_ty_opt = Some(attr.value),
      _ => {}
    }
  }
  if let Some(value_ty) = value_ty_opt {
    return Ok(match value_ty.as_ref() {
      "boolean" => match boolean_opt {
        Some(elem) => CellData::Boolean(parse_boolean(elem.as_ref())),
        None => CellData::Empty,
      },
      "currency" => match value_opt {
        Some(elem) => CellData::Currency(Decimal::try_from(decode(elem.as_ref()).as_ref())?),
        None => CellData::Empty,
      },
      "date" => match datetime_opt {
        Some(elem) => CellData::Datetime(parse_datetime(elem.as_ref())?),
        None => CellData::Empty,
      },
      "float" => match value_opt {
        Some(elem) => CellData::Float(decode(elem.as_ref()).as_ref().parse()?),
        None => CellData::Empty,
      },
      "percentage" => match value_opt {
        Some(elem) => {
          CellData::Percentage(IPpm32::from_decimal_f64(decode(elem.as_ref()).as_ref().parse()?)?)
        }
        None => CellData::Empty,
      },
      "string" => match string_opt {
        Some(elem) => CellData::String(decode(elem.as_ref()).as_ref().try_into()?),
        None => CellData::Empty,
      },
      "void" => CellData::Empty,
      _ => CellData::Unknown,
    });
  }
  if let Some(elem) = datetime_opt {
    return Ok(CellData::Datetime(parse_datetime(elem.as_ref())?));
  }
  if let Some(elem) = boolean_opt {
    return Ok(CellData::Boolean(parse_boolean(elem.as_ref())));
  }
  if let Some(elem) = string_opt {
    return Ok(CellData::String(decode(elem.as_ref()).as_ref().try_into()?));
  }
  if value_opt.is_some() { Ok(CellData::Unknown) } else { Ok(CellData::Empty) }
}

fn parse_cell_text<R>(
  buffer: &mut Vec<u8>,
  reader: &mut Reader<BufReader<ZipFile<'_, R>>>,
  cell_name: QName<'_>,
) -> crate::Result<OdsStr>
where
  R: Read + Seek,
{
  let mut text = OdsStr::new();
  let mut paragraph_depth = 0u32;
  loop {
    buffer.clear();
    match reader.read_event_into(buffer)? {
      Event::CData(elem) if paragraph_depth > 0 => {
        text.push_str(&elem.xml_content(XmlVersion::Implicit1_0))?;
      }
      Event::End(elem) => {
        let name = elem.name().0;
        match name {
          "text:p" => paragraph_depth = paragraph_depth.saturating_sub(1),
          _ => {
            if name == cell_name.0 {
              break;
            }
          }
        }
      }
      Event::Eof => break,
      Event::GeneralRef(elem) if paragraph_depth > 0 => {
        if let Ok(Some(ch)) = elem.resolve_char_ref() {
          text.push(ch)?;
        } else if let Some(value) = resolve_predefined_entity(elem.as_ref()) {
          text.push_str(value)?;
        }
      }
      Event::Start(elem) => {
        if elem.name().0 == "office:annotation" {
          let _ = reader.read_to_end_into(QName("office:annotation"), buffer)?;
        } else if elem.name().0 == "text:p" {
          if paragraph_depth > 0 || !text.is_empty() {
            text.push('\n')?;
          }
          paragraph_depth = paragraph_depth.saturating_add(1);
        } else if paragraph_depth > 0 {
          match elem.name().0 {
            "text:line-break" => text.push('\n')?,
            "text:s" => {
              let count = unit_number(&elem, "text:c")?;
              for _ in 0..count {
                text.push(' ')?;
              }
            }
            "text:tab" => text.push('\t')?,
            _ => {}
          }
        }
      }
      Event::Text(elem) if paragraph_depth > 0 => {
        text.push_str(&elem.xml_content(XmlVersion::Implicit1_0))?;
      }
      _ => {}
    }
  }
  Ok(text)
}

fn parse_named_expressions<R, const N: usize>(
  buffer: &mut Vec<u8>,
  reader: &mut Reader<BufReader<ZipFile<'_, R>>>,
) -> crate::Result<DynVectorU8<(OdsStr, OdsStr), N>>
where
  R: Read + Seek,
{
  let mut defined_names = DynVectorU8::new();
  loop {
    buffer.clear();
    match reader.read_event_into(buffer)? {
      Event::End(bs) if has_qname(["table:named-expressions"], bs.name()) => break,
      Event::Eof => break,
      Event::Start(bs) | Event::Empty(bs) => {
        if !has_qname(["table:named-range", "table:named-expression"], bs.name()) {
          continue;
        }
        let mut name = OdsStr::new();
        let mut formula = OdsStr::new();
        for attr_rslt in bs.attributes() {
          let attr = attr_rslt?;
          match attr.key.0 {
            "table:cell-range-address" | "table:expression" => {
              formula = decode(attr.value.as_ref()).as_ref().try_into()?;
            }
            "table:name" => {
              name = decode(attr.value.as_ref()).as_ref().try_into()?;
            }
            _ => {}
          }
        }
        defined_names.push((name, formula))?;
      }
      _ => {}
    }
  }
  Ok(defined_names)
}

fn parse_datetime(value: &str) -> crate::Result<Datetime<Utc>> {
  const DATE_TOKENS: &[CalendarToken] = &[
    CalendarToken::FourDigitYear,
    CalendarToken::Dash,
    CalendarToken::TwoDigitMonth,
    CalendarToken::Dash,
    CalendarToken::TwoDigitDay,
    CalendarToken::TimeZone,
  ];
  if let Ok(elem) = Datetime::from_iso8601(value.as_bytes()) {
    return Ok(elem);
  }
  let date = Date::parse(value.as_bytes(), DATE_TOKENS.iter().copied())?;
  Ok(Datetime::new(date, Time::ZERO, Utc))
}

fn parse_row<R>(
  buffer: &mut Vec<u8>,
  builder: &mut CsrRowBuilderU32<'_, CellData, ()>,
  reader: &mut Reader<BufReader<ZipFile<'_, R>>>,
) -> crate::Result<bool>
where
  R: Read + Seek,
{
  let mut col_idx = 0u32;
  let mut has_data = false;
  loop {
    buffer.clear();
    let evt = reader.read_event_into(buffer)?;
    match evt {
      Event::Empty(bs) => {
        if !has_qname(["table:covered-table-cell", "table:table-cell"], bs.name()) {
          continue;
        }
        let col_repeats = unit_number(&bs, "table:number-columns-repeated")?;
        let data = parse_cell_attributes(&bs)?;
        check_repeated_column(&data, col_repeats)?;
        has_data |= data != CellData::Empty;
        push_cell(builder, &mut col_idx, col_repeats, &data)?;
      }
      Event::End(bs) if has_qname(["table:table-row"], bs.name()) => break,
      Event::Eof => break,
      Event::Start(bs) => {
        let name = match bs.name().0 {
          "table:covered-table-cell" => QName("table:covered-table-cell"),
          "table:table-cell" => QName("table:table-cell"),
          _ => continue,
        };
        let col_repeats = unit_number(&bs, "table:number-columns-repeated")?;
        let mut data = parse_cell_attributes(&bs)?;
        if data == CellData::Empty {
          let text = parse_cell_text(buffer, reader, name)?;
          if !text.is_empty() {
            data = CellData::String(text);
          }
        } else {
          skip_cell_content(buffer, reader, name)?;
        }
        check_repeated_column(&data, col_repeats)?;
        has_data |= data != CellData::Empty;
        push_cell(builder, &mut col_idx, col_repeats, &data)?;
      }
      _ => {}
    }
  }
  Ok(has_data)
}

fn parse_table<R>(
  buffer: &mut Vec<u8>,
  reader: &mut Reader<BufReader<ZipFile<'_, R>>>,
) -> crate::Result<CsrU32<CellData, ()>>
where
  R: Read + Seek,
{
  let mut csr = CsrU32::new();
  let mut total_rows = 0u32;
  let mut trailing_empty_rows = 0u32;
  loop {
    buffer.clear();
    match reader.read_event_into(buffer)? {
      Event::Empty(bs) if has_qname(["table:table-row"], bs.name()) => {
        let remaining_rows = MAX_ROWS.saturating_sub(total_rows);
        let row_repeats = unit_number(&bs, "table:number-rows-repeated")?;
        let capped_repeats = row_repeats.min(remaining_rows);
        if capped_repeats == 0 {
          let _ = reader.read_to_end_into(QName("table:table"), buffer)?;
          break;
        }
        csr.push_empty_rows((0..capped_repeats).map(|_| ()))?;
        trailing_empty_rows = trailing_empty_rows.saturating_add(capped_repeats);
        total_rows = total_rows.saturating_add(capped_repeats);
      }
      Event::End(bs) if has_qname(["table:table"], bs.name()) => break,
      Event::Eof => break,
      Event::Start(bs) if has_qname(["table:table-row"], bs.name()) => {
        let remaining_rows = MAX_ROWS.saturating_sub(total_rows);
        let row_repeats = unit_number(&bs, "table:number-rows-repeated")?;
        let capped_repeats = row_repeats.min(remaining_rows);
        if capped_repeats == 0 {
          let _ = reader.read_to_end_into(QName("table:table"), buffer)?;
          break;
        }
        let mut builder = csr.row_builder(())?;
        let has_data = parse_row(buffer, &mut builder, reader)?;
        check_repeated_row(has_data, row_repeats)?;
        if has_data {
          drop(builder);
          trailing_empty_rows = 0;
        } else {
          builder.cancel();
          csr.push_empty_rows((0..capped_repeats).map(|_| ()))?;
          trailing_empty_rows = trailing_empty_rows.saturating_add(capped_repeats);
        }
        total_rows = total_rows.saturating_add(capped_repeats);
      }
      _ => {}
    }
  }
  csr.truncate(csr.rows().saturating_sub(trailing_empty_rows));
  Ok(csr)
}

fn push_cell(
  builder: &mut CsrRowBuilderU32<'_, CellData, ()>,
  col_idx: &mut u32,
  repeats: u32,
  data: &CellData,
) -> crate::Result<()> {
  let local_repeats = repeats.min(MAX_COLUMNS.saturating_sub(*col_idx));
  if data == &CellData::Empty {
    *col_idx = col_idx.saturating_add(local_repeats);
    return Ok(());
  }
  for _ in 0..local_repeats {
    builder.push(*col_idx, data.clone())?;
    *col_idx = col_idx.saturating_add(1);
  }
  Ok(())
}

fn skip_cell_content<R>(
  buffer: &mut Vec<u8>,
  reader: &mut Reader<BufReader<ZipFile<'_, R>>>,
  cell_name: QName<'_>,
) -> crate::Result<()>
where
  R: Read + Seek,
{
  let _ = reader.read_to_end_into(cell_name, buffer)?;
  Ok(())
}

fn unit_number(elem: &BytesStart<'_>, name: &str) -> crate::Result<u32> {
  Ok(if let Some(attr) = elem.try_get_attribute(name)? { attr.value.as_ref().parse()? } else { 1 })
}
