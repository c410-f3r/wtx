use crate::{
  collections::VectorUsize,
  odf::ods::{CellData, MIME, Ods},
};
use alloc::vec::Vec;
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

#[test]
fn csv_like() {
  const ODS: &str = r#"<office:document-content office:version="1.4">
        <office:scripts/>
        <office:font-face-decls>
            <style:font-face style:name="Aptos Narrow" svg:font-family="'Aptos Narrow'" style:font-family-generic="swiss"/>
            <style:font-face style:name="DejaVu Sans" svg:font-family="'DejaVu Sans'" style:font-family-generic="system" style:font-pitch="variable"/>
            <style:font-face style:name="Liberation Sans" svg:font-family="'Liberation Sans'" style:font-family-generic="swiss" style:font-pitch="variable"/>
            <style:font-face style:name="Lohit Devanagari" svg:font-family="'Lohit Devanagari'" style:font-family-generic="system" style:font-pitch="variable"/>
            <style:font-face style:name="Noto Sans CJK SC" svg:font-family="'Noto Sans CJK SC'" style:font-family-generic="system" style:font-pitch="variable"/>
            <style:font-face style:name="Noto Sans Devanagari" svg:font-family="'Noto Sans Devanagari'" style:font-family-generic="system" style:font-pitch="variable"/>
        </office:font-face-decls>
        <office:automatic-styles>
            <style:style style:name="ta1" style:family="table" style:master-page-name="PageStyle_5f_Planilha1">
                <style:table-properties table:display="true" style:writing-mode="lr-tb"/>
            </style:style>
            <style:table-cell-properties style:text-align-source="fix" style:repeat-content="false"/>
            <style:paragraph-properties fo:text-align="center" fo:margin-left="0cm"/>
            <style:text-properties style:use-window-font-color="true"/>
        </style:style>
        <style:style style:name="ce1" style:family="table-cell" style:parent-style-name="Default">
            <style:style style:name="co1" style:family="table-column"></style:style>
            <style:style style:name="co2" style:family="table-column">
                <style:table-column-properties fo:break-before="auto" style:column-width="2.565cm"/>
            </style:style>
            <style:style style:name="co3" style:family="table-column">
                <style:table-column-properties fo:break-before="auto" style:column-width="2.949cm"/>
            </style:style>
            <style:style style:name="co4" style:family="table-column">
                <style:table-column-properties fo:break-before="auto" style:column-width="1.91cm"/>
            </style:style>
            <style:style style:name="ro1" style:family="table-row">
                <style:table-row-properties style:row-height="0.631cm" fo:break-before="auto" style:use-optimal-row-height="false"/>
            </style:style>
            <style:style style:name="ro2" style:family="table-row">
                <style:table-row-properties style:row-height="0.487cm" fo:break-before="auto" style:use-optimal-row-height="true"/>
            </style:style>
        </office:automatic-styles>
        <office:body>
            <office:spreadsheet>
                <table:calculation-settings table:case-sensitive="false" table:automatic-find-labels="false" table:use-regular-expressions="false" table:use-wildcards="true" table:null-year="1950">
                    <table:iteration table:maximum-difference="0.0001"/>
                </table:calculation-settings>
                <table:table table:name="Planilha1" table:style-name="ta1">
                    <office:forms form:automatic-focus="false" form:apply-design-mode="false"/>
                    <table:table-column table:style-name="co1" table:number-columns-repeated="3" table:default-cell-style-name="Default"/>
                    <table:table-column table:style-name="co2" table:default-cell-style-name="Default"/>
                    <table:table-column table:style-name="co3" table:default-cell-style-name="Default"/>
                    <table:table-column table:style-name="co4" table:number-columns-repeated="16379" table:default-cell-style-name="Default"/>
                    <table:table-row table:style-name="ro1">
                        <table:table-cell table:style-name="ce1" office:value-type="string" calcext:value-type="string">
                            <text:p>Header 1</text:p>
                        </table:table-cell>
                        <table:table-cell table:style-name="ce1" office:value-type="string" calcext:value-type="string">
                            <text:p>Header 2</text:p>
                        </table:table-cell>
                        <table:table-cell table:style-name="ce1" office:value-type="string" calcext:value-type="string">
                            <text:p>Header 3</text:p>
                        </table:table-cell>
                        <table:table-cell table:number-columns-repeated="16381"/>
                    </table:table-row>
                    <table:table-row table:style-name="ro2">
                        <table:table-cell office:value-type="float" office:value="1" calcext:value-type="float">
                            <text:p>1</text:p>
                        </table:table-cell>
                        <table:table-cell office:value-type="string" calcext:value-type="string">
                            <text:p>A</text:p>
                        </table:table-cell>
                        <table:table-cell office:value-type="string" calcext:value-type="string">
                            <text:p>0.1</text:p>
                        </table:table-cell>
                        <table:table-cell table:number-columns-repeated="16381"/>
                    </table:table-row>
                    <table:table-row table:style-name="ro2">
                        <table:table-cell office:value-type="float" office:value="2" calcext:value-type="float">
                            <text:p>2</text:p>
                        </table:table-cell>
                        <table:table-cell office:value-type="string" calcext:value-type="string">
                            <text:p>B</text:p>
                        </table:table-cell>
                        <table:table-cell office:value-type="string" calcext:value-type="string">
                            <text:p>0.2</text:p>
                        </table:table-cell>
                        <table:table-cell table:number-columns-repeated="16381"/>
                    </table:table-row>
                    <table:table-row table:style-name="ro2">
                        <table:table-cell office:value-type="float" office:value="3" calcext:value-type="float">
                            <text:p>3</text:p>
                        </table:table-cell>
                        <table:table-cell office:value-type="string" calcext:value-type="string">
                            <text:p>C</text:p>
                        </table:table-cell>
                        <table:table-cell office:value-type="string" calcext:value-type="string">
                            <text:p>0.3</text:p>
                        </table:table-cell>
                        <table:table-cell table:number-columns-repeated="16381"/>
                    </table:table-row>
                    <table:table-row table:style-name="ro2">
                        <table:table-cell office:value-type="float" office:value="4" calcext:value-type="float">
                            <text:p>4</text:p>
                        </table:table-cell>
                        <table:table-cell office:value-type="string" calcext:value-type="string">
                            <text:p>D</text:p>
                        </table:table-cell>
                        <table:table-cell office:value-type="string" calcext:value-type="string">
                            <text:p>0.4</text:p>
                        </table:table-cell>
                        <table:table-cell table:number-columns-repeated="16381"/>
                    </table:table-row>
                    <table:table-row table:style-name="ro2" table:number-rows-repeated="1048570">
                        <table:table-cell table:number-columns-repeated="16384"/>
                    </table:table-row>
                    <table:table-row table:style-name="ro2">
                        <table:table-cell table:number-columns-repeated="16384"/>
                    </table:table-row>
                </table:table>
                <table:named-expressions/>
            </office:spreadsheet>
        </office:body>
    </office:document-content>"#;

  let reader = build_zip(ODS.as_bytes());
  let ods = Ods::from_compressed(&mut VectorUsize::new(), reader).unwrap();
  let sheet = ods.sheet_by_name("Planilha1").unwrap();
  assert_eq!(sheet.name.as_deref(), Some("Planilha1"));
  assert_eq!(sheet.csr.rows(), 5);
  assert_eq!(sheet.csr.columns(), 3);
  let expected = [
    [
      Some(CellData::String("Header 1".try_into().unwrap())),
      Some(CellData::String("Header 2".try_into().unwrap())),
      Some(CellData::String("Header 3".try_into().unwrap())),
    ],
    [
      Some(CellData::Float(1.0)),
      Some(CellData::String("A".try_into().unwrap())),
      Some(CellData::String("0.1".try_into().unwrap())),
    ],
    [
      Some(CellData::Float(2.0)),
      Some(CellData::String("B".try_into().unwrap())),
      Some(CellData::String("0.2".try_into().unwrap())),
    ],
    [
      Some(CellData::Float(3.0)),
      Some(CellData::String("C".try_into().unwrap())),
      Some(CellData::String("0.3".try_into().unwrap())),
    ],
    [
      Some(CellData::Float(4.0)),
      Some(CellData::String("D".try_into().unwrap())),
      Some(CellData::String("0.4".try_into().unwrap())),
    ],
  ];
  for (row_idx, row) in expected.iter().enumerate() {
    for (column_idx, cell) in row.iter().enumerate() {
      assert_eq!(
        sheet.csr.get(row_idx.try_into().unwrap(), column_idx.try_into().unwrap()),
        cell.as_ref(),
        "cell ({row_idx}, {column_idx})"
      );
    }
  }
}

#[test]
fn empty_rows() {
  const ODS: &str = r#"<office:document-content office:version="1.4">
    <office:body>
      <office:spreadsheet>
        <table:table table:name="Sheet1">
          <table:table-row table:number-rows-repeated="2">
            <table:table-cell table:number-columns-repeated="16384"/>
          </table:table-row>
          <table:table-row>
            <table:table-cell table:number-columns-repeated="2"/>
            <table:table-cell office:value-type="string"><text:p>A</text:p></table:table-cell>
          </table:table-row>
          <table:table-row table:number-rows-repeated="3">
            <table:table-cell table:number-columns-repeated="16384"/>
          </table:table-row>
          <table:table-row>
            <table:table-cell office:value-type="string"><text:p>B</text:p></table:table-cell>
          </table:table-row>
          <table:table-row table:number-rows-repeated="10">
            <table:table-cell table:number-columns-repeated="16384"/>
          </table:table-row>
        </table:table>
      </office:spreadsheet>
    </office:body>
  </office:document-content>"#;

  let reader = build_zip(ODS.as_bytes());
  let ods = Ods::from_compressed(&mut VectorUsize::new(), reader).unwrap();
  let sheet = ods.sheet_by_name("Sheet1").unwrap();
  assert_eq!(sheet.csr.rows(), 7);
  assert_eq!(sheet.csr.columns(), 3);
  assert_eq!(sheet.csr.get(2, 2), Some(&CellData::String("A".try_into().unwrap())));
  assert_eq!(sheet.csr.get(6, 0), Some(&CellData::String("B".try_into().unwrap())));
  for row_idx in [0, 1, 3, 4, 5] {
    for column_idx in 0..3 {
      assert_eq!(sheet.csr.get(row_idx, column_idx), None, "cell ({row_idx}, {column_idx})");
    }
  }
}

fn build_zip(data: &[u8]) -> Cursor<Vec<u8>> {
  const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2">
  <manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/>
  <manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>
</manifest:manifest>"#;

  let mut zip_writer = ZipWriter::new(Cursor::new(Vec::new()));
  let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
  zip_writer.start_file("mimetype", options).unwrap();
  zip_writer.write_all(MIME.as_bytes()).unwrap();
  zip_writer.start_file("META-INF/manifest.xml", options).unwrap();
  zip_writer.write_all(MANIFEST.as_bytes()).unwrap();
  zip_writer.start_file("content.xml", options).unwrap();
  zip_writer.write_all(data).unwrap();
  zip_writer.finish().unwrap()
}
