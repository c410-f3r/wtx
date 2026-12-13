use crate::{
  codec::{Decode, FromRadix10 as _},
  collections::VectorUsize,
  misc::{bytes_split_once1, from_ascii},
  net::{NetError, Stream, StreamReader as _},
  smtp::{
    BUFFER_INCREMENT_LEN, SmtpError,
    protocol::{LinesRange, LinesStr, MAX_LINE_LEN},
    smtp_cc::_SmtpCc,
    smtp_cc_wrappers::SmtpDecodeWrapper,
  },
  tls::{TlsCtx, TlsStream},
};
use core::hint::cold_path;

#[derive(Debug)]
pub(crate) struct Reply<'bytes, 'lr> {
  code: u16,
  esc: [u8; 3],
  lines_str: LinesStr<'bytes, 'lr>,
}

impl<'bytes, 'lr> Reply<'bytes, 'lr> {
  pub(crate) async fn parse<S, TCX>(
    buffer: &'bytes mut VectorUsize<u8>,
    lines_range: &'lr mut LinesRange,
    stream: &mut TlsStream<S, TCX, true>,
  ) -> crate::Result<Self>
  where
    S: Stream,
    TCX: TlsCtx,
  {
    buffer.clear();
    lines_range.clear();
    let mut line_begin = 0u16;
    let mut valid_len = 0u16;
    let (code, esc, is_multiline) = loop {
      let Some(elem) = decode_next_line(
        buffer.get(..usize::from(valid_len)).unwrap_or_default(),
        &mut line_begin,
        lines_range,
      )?
      else {
        read_more(buffer, stream, &mut valid_len).await?;
        continue;
      };
      break (elem.code, elem.esc, elem.is_multiline);
    };
    if !is_multiline {
      return Ok(Self {
        code,
        esc,
        lines_str: Self::build_lines_str(buffer, lines_range, valid_len),
      });
    }
    loop {
      let Some(elem) = decode_next_line(
        buffer.get(..usize::from(valid_len)).unwrap_or_default(),
        &mut line_begin,
        lines_range,
      )?
      else {
        read_more(buffer, stream, &mut valid_len).await?;
        continue;
      };
      if elem.code != code {
        return Err(SmtpError::MismatchedCode.into());
      }
      if elem.esc != esc {
        return Err(SmtpError::MismatchedEsc.into());
      }
      if !elem.is_multiline {
        break;
      }
    }
    Ok(Self { code, esc, lines_str: Self::build_lines_str(buffer, lines_range, valid_len) })
  }

  pub(crate) fn has_esc(&self) -> bool {
    self.esc != [0; 3]
  }

  pub(crate) const fn is_2xx(&self) -> bool {
    matches!(self.code, 200..=299)
  }

  fn build_lines_str(
    buffer: &'bytes VectorUsize<u8>,
    lines_range: &'lr LinesRange,
    valid_len: u16,
  ) -> LinesStr<'bytes, 'lr> {
    let bytes = buffer.get(..usize::from(valid_len)).unwrap_or_default();
    // Safety: The `parse` method constructs valid parameters
    unsafe { LinesStr::new(bytes, lines_range) }
  }

  pub(crate) const fn code(&self) -> u16 {
    self.code
  }

  pub(crate) const fn lines_str(&self) -> LinesStr<'bytes, 'lr> {
    self.lines_str
  }
}

#[derive(Debug)]
struct ReplyLine {
  code: u16,
  esc: [u8; 3],
  is_multiline: bool,
}

impl<'inner> Decode<'inner, _SmtpCc> for Option<ReplyLine> {
  #[inline]
  fn decode(dw: &mut SmtpDecodeWrapper<'inner, '_>) -> crate::Result<Self> {
    let available_bytes = dw.bytes().get(usize::from(dw.curr_idx())..).unwrap_or_default();
    let Some((line, _after_line)) = bytes_split_once1(available_bytes, b'\n') else {
      cold_path();
      return Ok(None);
    };
    if line.len() > MAX_LINE_LEN.into() {
      cold_path();
      return Err(SmtpError::LineOverflow.into());
    }
    let mut local_idx = 4u16;
    let actual_line = line.strip_suffix(b"\r").unwrap_or(line);
    if actual_line.is_empty() {
      cold_path();
      return Err(SmtpError::EmptyLine.into());
    }
    let [c0, c1, c2, after_code @ ..] = actual_line else {
      cold_path();
      return Err(SmtpError::LineDoesNotHaveCode.into());
    };
    let code = u16::from_radix_10(&[*c0, *c1, *c2])?;
    let next_idx = dw.curr_idx().wrapping_add(line.len().try_into()?).wrapping_add(1);
    let (after_sep, is_multiline) = if let [first, rest @ ..] = after_code {
      match first {
        b'-' => (rest, true),
        b' ' => (rest, false),
        _ => return Err(SmtpError::InvalidReply.into()),
      }
    } else {
      // `250\r\n`
      *dw.curr_idx_mut() = next_idx;
      return Ok(Some(ReplyLine { code, esc: [0; 3], is_multiline: false }));
    };
    let mut body = after_sep;
    let mut esc = [0; 3];
    if let [class, b'.', subject, b'.', detail, b' ', after_esc @ ..] = after_sep {
      let b0 = class.wrapping_sub(b'0');
      let b1 = subject.wrapping_sub(b'0');
      let b2 = detail.wrapping_sub(b'0');
      body = after_esc;
      esc = [b0, b1, b2];
      local_idx = 10;
    }
    let _ = from_ascii(body)?;
    let begin = dw.curr_idx().wrapping_add(local_idx);
    let end = begin.wrapping_add(body.len().try_into()?);
    dw.lines_range_mut().push((begin..end).into())?;
    *dw.curr_idx_mut() = next_idx;
    Ok(Some(ReplyLine { code, esc, is_multiline }))
  }
}

#[inline]
fn decode_next_line(
  bytes: &[u8],
  line_begin: &mut u16,
  lines_range: &mut LinesRange,
) -> crate::Result<Option<ReplyLine>> {
  let mut dw = SmtpDecodeWrapper::new(bytes, lines_range);
  *dw.curr_idx_mut() = *line_begin;
  let elem = <Option<ReplyLine>>::decode(&mut dw)?;
  if elem.is_some() {
    *line_begin = dw.curr_idx();
  }
  Ok(elem)
}

#[inline]
async fn read_more<S, TCX>(
  buffer: &mut VectorUsize<u8>,
  stream: &mut TlsStream<S, TCX, true>,
  valid_len: &mut u16,
) -> crate::Result<()>
where
  S: Stream,
  TCX: TlsCtx,
{
  if usize::from(*valid_len) == buffer.len() {
    buffer.extend_from_copyable_slice(&[0; BUFFER_INCREMENT_LEN])?;
  }
  let slice = buffer.get_mut(usize::from(*valid_len)..).unwrap_or_default();
  let Some(read) = stream.read(slice.into()).await? else {
    return Err(NetError::AbruptDisconnect.into());
  };
  *valid_len = u16::try_from(read.get())
    .ok()
    .and_then(|len| valid_len.checked_add(len))
    .ok_or(SmtpError::MessageOverflow)?;
  Ok(())
}

#[cfg(test)]
mod tests {
  use crate::{
    collections::VectorUsize,
    smtp::{protocol::LinesRange, tests::build_reply},
  };

  #[test]
  fn multi_line() {
    test(
      concat!(
        "550-5.7.1 The message was rejected\r\n",
        "550-5.7.1 because the sending IP is on a blocklist\r\n",
        "550 5.7.1 See https://example.com/blocked\r\n",
      ),
      550,
      [5, 7, 1],
      &[
        "The message was rejected",
        "because the sending IP is on a blocklist",
        "See https://example.com/blocked",
      ],
    );
  }

  #[test]
  fn one_line() {
    test("250 2.1.0 Ok\r\n", 250, [2, 1, 0], &["Ok"]);
  }

  #[track_caller]
  fn test(data: &str, code: u16, esc: [u8; 3], lines: &[&str]) {
    let mut buffer = VectorUsize::new();
    let mut lines_range = LinesRange::new();
    let reply = build_reply(&mut buffer, data.as_bytes(), &mut lines_range);
    assert_eq!(reply.code, code);
    assert_eq!(reply.esc, esc);
    let mut iter = reply.lines_str.into_iter();
    for expected_line in lines {
      assert_eq!(iter.next().unwrap(), *expected_line);
    }
    assert!(iter.next().is_none());
  }
}
