#[cfg(test)]
mod tests;

macro_rules! check_headers {
  ($headers:expr, $($header:expr),*) => {{
    let rslt = check_headers(
      [
        (HeaderNameStatic::CONNECTION, Some(b"upgrade")),
        (HeaderNameStatic::UPGRADE, Some(b"websocket")),
        $($header,)*
      ],
      $headers
    );
    drop(check_header_value(rslt[0]));
    drop(check_header_value(rslt[1]));
    rslt
  }};
}

use crate::{
  codec::{Base64Alphabet, base64_encode, base64_encoded_len},
  collections::{SingleTypeStorage, SuffixGuardVectorMut},
  crypto::{Hash as _, Sha1Global},
  http::{GenericHeader as _, GenericRequest as _, HeaderNameStatic, HttpError, Method},
  misc::{Lease, bytes_split1},
  net::{Stream, StreamWriter as _, Uri},
  rng::{CryptoRng, Rng, SeedableRng as _, Xorshift64},
  tls::{TlsAcceptor, TlsConfig, TlsConnector, TlsCtx, TlsCtxSk},
  web_socket::{
    WebSocket, WebSocketAcceptor, WebSocketCompressionParams, WebSocketConnector, WebSocketError,
    web_socket_compression::NegotiatedWebSocketCompressionParams as _,
  },
};
use httparse::{EMPTY_HEADER, Header, Request, Response, Status};

const MAX_HEADERS: usize = 16;
const READ_INCREMENT: usize = 1024;
const VERSION: &str = "13";

impl<C, E, R> WebSocketAcceptor<C, R>
where
  C: WebSocketCompressionParams<false>,
  E: From<crate::Error>,
  R: FnOnce(&Request<'_, '_>) -> Result<bool, E>,
{
  /// Reads external data to establish an WebSocket connection.
  #[inline]
  pub async fn accept<RNG, S, TCG, TCX>(
    mut self,
    tls_acceptor: TlsAcceptor<RNG, S, TCG>,
  ) -> Result<WebSocket<C::NegotiatedCompressionParams, S, TCX, false>, E>
  where
    RNG: CryptoRng,
    S: Stream,
    TCG: Lease<TlsConfig<TCX>> + SingleTypeStorage<Item = TCX>,
    TCX: TlsCtxSk,
  {
    self.wsb.clear();
    let mut tls_stream = tls_acceptor.accept().await?.tls_stream;
    let nb = &mut self.wsb.network_buffer;
    loop {
      let _ = nb
        .read_arbitrary(READ_INCREMENT, &mut tls_stream)
        .await?
        .ok_or(WebSocketError::ClosedConnection)
        .map_err(crate::Error::from)?;
      let mut req_buffer = [EMPTY_HEADER; MAX_HEADERS];
      let mut req = Request::new(&mut req_buffer);
      let buffer = nb.current();
      match req.parse(buffer).map_err(From::from)? {
        Status::Complete(len) => {
          if !(self.req)(&req)? {
            build_and_send_res400(&mut tls_stream).await?;
            return Err(crate::Error::from(WebSocketError::ClosedHandshake).into());
          }
          if !req.method().trim_ascii().eq_ignore_ascii_case(b"get") {
            build_and_send_res400(&mut tls_stream).await?;
            return Err(
              crate::Error::from(HttpError::UnexpectedHttpMethod { expected: Some(Method::Get) })
                .into(),
            );
          }
          let mut key_buffer = [0; 30];
          let swa = match Self::check_req_headers(&mut self.no_masking, &req, &mut key_buffer) {
            Ok(el) => el,
            Err(err) => {
              build_and_send_res400(&mut tls_stream).await?;
              return Err(err.into());
            }
          };
          let nc = self.compression.negotiate(req.headers.iter())?;
          let res_headers = nc.res_headers();
          build_and_send_res101(swa, self.no_masking, &res_headers, &mut tls_stream).await?;
          self.wsb.network_buffer.set_indices(len, len);
          let rng = Xorshift64::from_simple_seed()?;
          return Ok(WebSocket::new(nc, self.no_masking, rng, tls_stream, self.wsb));
        }
        Status::Partial => {}
      }
    }
  }

  fn check_req_headers<'kb>(
    no_masking: &mut bool,
    req: &Request<'_, '_>,
    key_buffer: &'kb mut [u8; 30],
  ) -> crate::Result<&'kb [u8]> {
    let [_, _, b2, b3, b4] = check_headers!(
      req.headers,
      (HeaderNameStatic::SEC_WEBSOCKET_EXTENSIONS, None),
      (HeaderNameStatic::SEC_WEBSOCKET_KEY, None),
      (HeaderNameStatic::SEC_WEBSOCKET_VERSION, Some(VERSION.as_bytes()))
    );
    *no_masking &= check_header_value(b2).is_ok_and(has_no_masking);
    let key = check_header_value(b3)?;
    let _ = check_header_value(b4)?;
    Ok(derived_key(key_buffer, key))
  }
}

impl<'headers, C, E, H, R> WebSocketConnector<C, H, R>
where
  C: WebSocketCompressionParams<true>,
  E: From<crate::Error>,
  H: IntoIterator<Item = (&'headers str, &'headers str)>,
  R: FnOnce(&Response<'_, '_>) -> Result<(), E>,
{
  /// Sends data to establish an WebSocket connection.
  #[inline]
  pub async fn connect<RNG, S, STR, TCG, TCX, U>(
    mut self,
    tls_connector: TlsConnector<RNG, S, TCG, U>,
  ) -> Result<WebSocket<C::NegotiatedCompressionParams, S, TCX, true>, E>
  where
    RNG: CryptoRng,
    S: Stream,
    STR: Lease<str>,
    TCG: Lease<TlsConfig<TCX>> + SingleTypeStorage<Item = TCX>,
    TCX: TlsCtx,
    U: Lease<Uri<STR>> + SingleTypeStorage<Item = STR>,
  {
    self.wsb.clear();
    let mut out = tls_connector.connect().await?;
    let key_buffer = &mut [0; 26];
    let key = {
      let mut sw = self.wsb.network_buffer.suffix_pusher();
      let key = build_req(
        &self.compression,
        &mut sw,
        self.headers,
        key_buffer,
        self.no_masking,
        &mut out.rng,
        out.uri.lease(),
      )?;
      out.tls_stream.write_all(sw.curr()).await?;
      key
    };
    let (nc, len) = loop {
      let nb = &mut self.wsb.network_buffer;
      let _ = nb
        .read_arbitrary(READ_INCREMENT, &mut out.tls_stream)
        .await?
        .ok_or(WebSocketError::ClosedConnection)
        .map_err(crate::Error::from)?;
      let mut httparse_headers = [EMPTY_HEADER; MAX_HEADERS];
      let mut res = Response::new(&mut httparse_headers);
      let buffer = nb.current();
      let len = match res.parse(buffer).map_err(From::from)? {
        Status::Complete(len) => len,
        Status::Partial => continue,
      };
      if res.code != Some(101) {
        return Err(
          crate::Error::from(WebSocketError::MissingSwitchingProtocols { found: res.code }).into(),
        );
      }
      (self.res_cb)(&res)?;
      let [_, _, b2, b3] = check_headers!(
        res.headers,
        (HeaderNameStatic::SEC_WEBSOCKET_ACCEPT, Some(derived_key(&mut [0; 30], key))),
        (HeaderNameStatic::SEC_WEBSOCKET_EXTENSIONS, None)
      );
      drop(check_header_value(b2));
      self.no_masking &= check_header_value(b3).is_ok_and(has_no_masking);
      break (self.compression.negotiate(res.headers.iter())?, len);
    };
    self.wsb.network_buffer.set_indices(len, len);
    let rng = Xorshift64::from_simple_seed()?;
    Ok(WebSocket::new(nc, self.no_masking, rng, out.tls_stream, self.wsb))
  }
}

fn base64_from_array<'output, const I: usize, const O: usize>(
  input: &[u8; I],
  output: &'output mut [u8; O],
) -> &'output [u8] {
  const {
    let rslt = if let Some(elem) = base64_encoded_len(I, false) { elem } else { 0 };
    assert!(O >= rslt);
  }
  base64_encode(Base64Alphabet::Standard, input, output).map_or_default(str::as_bytes)
}

/// Client request
fn build_req<'headers, 'kb, C, RNG, STR>(
  compression: &C,
  sw: &mut SuffixGuardVectorMut<'_, usize, u8>,
  headers: impl IntoIterator<Item = (&'headers str, &'headers str)>,
  key_buffer: &'kb mut [u8; 26],
  no_masking: bool,
  rng: &mut RNG,
  uri: &Uri<STR>,
) -> crate::Result<&'kb [u8]>
where
  C: WebSocketCompressionParams<true>,
  RNG: CryptoRng,
  STR: Lease<str>,
{
  let host = match uri.port() {
    Some(80 | 443) => uri.hostname().as_bytes(),
    _ => uri.host().as_bytes(),
  };
  let key = gen_key(key_buffer, rng);
  let _ = sw.inner_mut().extend_from_copyable_slices([
    b"GET ",
    uri.relative_reference_slash().as_bytes(),
    b" HTTP/1.1\r\n",
    b"Connection: Upgrade\r\n",
    b"Host: ",
    host,
    b"\r\n",
    b"Sec-WebSocket-Key: ",
    key,
    b"\r\n",
    no_masking_bytes(no_masking),
    b"Sec-WebSocket-Version: 13\r\n",
    b"Upgrade: websocket\r\n",
    compression.req_headers().as_ref(),
  ])?;
  for (name, value) in headers {
    let _ = sw.inner_mut().extend_from_copyable_slices([
      name.as_bytes(),
      b": ",
      value.as_bytes(),
      b"\r\n",
    ])?;
  }
  sw.inner_mut().extend_from_copyable_slice(b"\r\n")?;
  Ok(key)
}

async fn build_and_send_res400<S>(stream: &mut S) -> crate::Result<()>
where
  S: Stream,
{
  stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n").await?;
  Ok(())
}

/// Server response
async fn build_and_send_res101<S>(
  key: &[u8],
  no_masking: bool,
  res_headers: &[u8],
  stream: &mut S,
) -> crate::Result<()>
where
  S: Stream,
{
  let begin = b"HTTP/1.1 101 Switching Protocols\r\n";
  let middle = b"Connection: Upgrade\r\nSec-WebSocket-Accept: ";
  let end = b"\r\nUpgrade: websocket\r\n\r\n";
  stream
    .write_all_vectored(&[begin, no_masking_bytes(no_masking), res_headers, middle, key, end])
    .await?;
  Ok(())
}

fn check_header_value((name, value): (HeaderNameStatic, Option<&[u8]>)) -> crate::Result<&[u8]> {
  let Some(elem) = value else {
    return Err(crate::Error::from(HttpError::MissingHeader(name)));
  };
  Ok(elem)
}

fn check_headers<'headers, const N: usize>(
  array: [(HeaderNameStatic, Option<&[u8]>); N],
  headers: &'headers [Header<'_>],
) -> [(HeaderNameStatic, Option<&'headers [u8]>); N] {
  let mut rslt = [(HeaderNameStatic::ACCEPT, None); N];
  for header in headers {
    let trimmed_name = header.name().trim_ascii();
    let trimmed_value = header.value().trim_ascii();
    for ((name, value_opt), rslt_elem) in array.into_iter().zip(&mut rslt) {
      let has_name = rslt_elem.1.is_none() && trimmed_name.eq_ignore_ascii_case(name.bytes());
      if has_name {
        if let Some(value) = value_opt {
          for sub_value in bytes_split1(trimmed_value, b',') {
            if sub_value.trim_ascii().eq_ignore_ascii_case(value) {
              *rslt_elem = (name, Some(sub_value));
              break;
            }
          }
          if rslt_elem.1.is_some() {
            break;
          }
        } else {
          *rslt_elem = (name, Some(trimmed_value));
        }
      }
    }
  }
  rslt
}

fn derived_key<'buffer>(buffer: &'buffer mut [u8; 30], key: &[u8]) -> &'buffer [u8] {
  let array = Sha1Global::digest([key, b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"]);
  base64_from_array(&array, buffer)
}

fn gen_key<'buffer>(buffer: &'buffer mut [u8; 26], rng: &mut impl Rng) -> &'buffer [u8] {
  base64_from_array(&rng.u8_16(), buffer)
}

const fn has_no_masking(el: &[u8]) -> bool {
  el.eq_ignore_ascii_case(b"no-masking")
}

const fn no_masking_bytes(no_masking: bool) -> &'static [u8] {
  if no_masking { b"Sec-WebSocket-Extensions: no-masking\r\n" } else { &[] }
}
