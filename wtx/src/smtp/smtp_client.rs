use crate::{
  collections::{SingleTypeStorage, VectorUsize},
  misc::{Lease, bytes_split1},
  net::{ConnectionState, Stream, StreamWriter as _},
  smtp::{
    Message, SmtpError,
    protocol::{LinesRange, reply::Reply},
  },
  tls::{TlsCtx, TlsStream},
};

const MIME_BOUNDARY: &str = "wtx-smtp-boundary";

/// SMTP client
#[derive(Debug)]
pub struct SmtpClient<S, TCX> {
  buffer: VectorUsize<u8>,
  lines_range: LinesRange,
  stream: TlsStream<S, TCX, true>,
}

impl<S, TCX> SmtpClient<S, TCX>
where
  S: Stream,
  TCX: TlsCtx,
{
  /// New instance from raw parameters.
  ///
  /// Should be preceded by a SMTP handshake.
  #[inline]
  pub const fn new(
    buffer: VectorUsize<u8>,
    lines_range: LinesRange,
    stream: TlsStream<S, TCX, true>,
  ) -> Self {
    Self { buffer, lines_range, stream }
  }

  /// See [`ConnectionState`].
  #[inline]
  pub const fn connection_state(&self) -> ConnectionState {
    self.stream.connection_state()
  }

  /// Sends `QUIT` and gracefully closes the connection.
  #[inline]
  pub async fn quit(&mut self) -> crate::Result<()> {
    self.write_commands(&[b"QUIT\r\n"]).await?;
    let reply = Reply::parse(&mut self.buffer, &mut self.lines_range, &mut self.stream).await?;
    if reply.code() != 221 {
      return Err(SmtpError::UnexpectedResponseCode.into());
    }
    self.stream.send_close_notify().await
  }

  /// Sends a message to all of its recipients.
  #[inline]
  pub async fn send<V>(&mut self, message: Message<V>) -> crate::Result<()>
  where
    V: Lease<[V::Item]> + SingleTypeStorage,
    V::Item: Lease<str>,
  {
    let mut needs_reset = false;
    let rslt = self.send_transaction(message, &mut needs_reset).await;
    if rslt.is_err() && needs_reset {
      let _reset_rslt = self.reset_transaction().await;
    }
    rslt
  }

  async fn reset_transaction(&mut self) -> crate::Result<()> {
    if !self.stream.connection_state().is_open() {
      return Ok(());
    }
    self.write_commands(&[b"RSET\r\n"]).await?;
    let reply = Reply::parse(&mut self.buffer, &mut self.lines_range, &mut self.stream).await?;
    if !reply.is_2xx() {
      return Err(SmtpError::UnexpectedResponseCode.into());
    }
    Ok(())
  }

  async fn send_transaction<V>(
    &mut self,
    message: Message<V>,
    needs_reset: &mut bool,
  ) -> crate::Result<()>
  where
    V: Lease<[V::Item]> + SingleTypeStorage,
    V::Item: Lease<str>,
  {
    let from = message.from().lease();
    let html_body = message.html_body().map(Lease::lease);
    let subject = message.subject().lease();
    let text_body = message.text_body().map(Lease::lease);
    let to = message.to().lease();
    self.write_commands(&[b"MAIL FROM:<", from.as_bytes(), b">\r\n"]).await?;
    *needs_reset = true;
    if !Reply::parse(&mut self.buffer, &mut self.lines_range, &mut self.stream).await?.is_2xx() {
      return Err(SmtpError::UnexpectedResponseCode.into());
    }
    for recipient in to {
      self.write_commands(&[b"RCPT TO:<", recipient.lease().as_bytes(), b">\r\n"]).await?;
      if !Reply::parse(&mut self.buffer, &mut self.lines_range, &mut self.stream).await?.is_2xx() {
        return Err(SmtpError::UnexpectedResponseCode.into());
      }
    }
    self.write_commands(&[b"DATA\r\n"]).await?;
    if Reply::parse(&mut self.buffer, &mut self.lines_range, &mut self.stream).await?.code() != 354
    {
      return Err(SmtpError::UnexpectedResponseCode.into());
    }
    *needs_reset = false;
    self.write_body(from, html_body, subject, text_body, to).await?;
    *needs_reset = true;
    if !Reply::parse(&mut self.buffer, &mut self.lines_range, &mut self.stream).await?.is_2xx() {
      return Err(SmtpError::UnexpectedResponseCode.into());
    }
    *needs_reset = false;
    Ok(())
  }

  async fn write_body<T>(
    &mut self,
    from: &str,
    html_body_opt: Option<&str>,
    subject: &str,
    text_body_opt: Option<&str>,
    to: &[T],
  ) -> crate::Result<()>
  where
    T: Lease<str>,
  {
    self.buffer.clear();
    let _ = self.buffer.extend_from_copyable_slices([b"From: ", from.as_bytes(), b"\r\nTo: "])?;
    let mut iter = to.iter();
    if let Some(recipient) = iter.next() {
      self.buffer.extend_from_copyable_slice(recipient.lease().as_bytes())?;
    }
    for recipient in iter {
      let _ = self.buffer.extend_from_copyable_slices([b", ", recipient.lease().as_bytes()])?;
    }
    let _ =
      self.buffer.extend_from_copyable_slices([b"\r\nSubject: ", subject.as_bytes(), b"\r\n"])?;
    match (html_body_opt, text_body_opt) {
      (Some(html_body), Some(text_body)) => {
        let _ = self.buffer.extend_from_copyable_slices([
          b"MIME-Version: 1.0\r\nContent-Type: multipart/alternative; boundary=\"",
          MIME_BOUNDARY.as_bytes(),
          b"\"\r\n\r\n",
        ])?;
        append_mime_part(&mut self.buffer, "text/plain", text_body)?;
        append_mime_part(&mut self.buffer, "text/html", html_body)?;
        let _ =
          self.buffer.extend_from_copyable_slices([b"--", MIME_BOUNDARY.as_bytes(), b"--\r\n"])?;
      }
      (None, Some(body)) => {
        self.buffer.extend_from_copyable_slice(b"\r\n")?;
        append_body_lines(&mut self.buffer, body)?;
      }
      (Some(html_body), None) => {
        let _ = self.buffer.extend_from_copyable_slices([
          b"MIME-Version: 1.0\r\nContent-Type: text/html; charset=UTF-8\r\n\r\n",
        ])?;
        append_body_lines(&mut self.buffer, html_body)?;
      }
      (None, None) => return Err(SmtpError::MessageBodyIsNotSet.into()),
    }
    self.buffer.extend_from_copyable_slice(b".\r\n")?;
    self.stream.write_all(&self.buffer).await?;
    Ok(())
  }

  async fn write_commands(&mut self, commands: &[&[u8]]) -> crate::Result<()> {
    self.buffer.clear();
    let _ = self.buffer.extend_from_copyable_slices(commands)?;
    self.stream.write_all(&self.buffer).await
  }
}

fn append_body_lines(buffer: &mut VectorUsize<u8>, body: &str) -> crate::Result<()> {
  let mut line_iter = bytes_split1(body.as_bytes(), b'\n').peekable();
  while let Some(line) = line_iter.next() {
    if line_iter.peek().is_none() && line.is_empty() {
      break;
    }
    let iter = line.strip_suffix(b"\r").unwrap_or(line);
    if iter.first() == Some(&b'.') {
      buffer.extend_from_copyable_slice(b".")?;
    }
    let _ = buffer.extend_from_copyable_slices([iter, b"\r\n"])?;
  }
  Ok(())
}

fn append_mime_part(
  buffer: &mut VectorUsize<u8>,
  content_type: &str,
  body: &str,
) -> crate::Result<()> {
  let _ = buffer.extend_from_copyable_slices([
    b"--",
    MIME_BOUNDARY.as_bytes(),
    b"\r\nContent-Type: ",
    content_type.as_bytes(),
    b"; charset=UTF-8\r\n\r\n",
  ])?;
  append_body_lines(buffer, body)
}
