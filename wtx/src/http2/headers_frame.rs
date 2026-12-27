use alloc::string::String;

use crate::{
  collections::ArrayStrU8,
  http::{
    Header, HeaderNameStatic, Headers, HttpRecvParams, Method, MsgBufferString, Protocol,
    StatusCode, U31,
  },
  http2::{
    Http2Error,
    common_flags::CommonFlags,
    frame_init::{FrameInit, FrameInitTy},
    hpack_decoder::HpackDecoder,
    hpack_header::HpackHeaderBasic,
    hpack_static_headers::{HpackStaticRequestHeaders, HpackStaticResponseHeaders},
    misc::{protocol_err, trim_frame_pad},
  },
  misc::LeaseMut as _,
  net::UriReset,
  num::Usize,
};

// Some fields of `hsreqh` are only meant to be used locally for writing purposes.
#[derive(Debug)]
pub(crate) struct HeadersFrame<'uri> {
  cf: CommonFlags,
  hsreqh: HpackStaticRequestHeaders<'uri>,
  hsresph: HpackStaticResponseHeaders,
  is_over_size: bool,
  stream_id: U31,
}

impl<'uri> HeadersFrame<'uri> {
  pub(crate) const fn new(
    (hsreqh, hsresph): (HpackStaticRequestHeaders<'uri>, HpackStaticResponseHeaders),
    stream_id: U31,
  ) -> Self {
    Self { cf: CommonFlags::empty(), hsreqh, hsresph, is_over_size: false, stream_id }
  }

  pub(crate) const fn bytes(&self) -> [u8; 9] {
    FrameInit::new(self.cf, 0, self.stream_id, FrameInitTy::Headers).bytes()
  }

  pub(crate) const fn has_eos(&self) -> bool {
    self.cf.has_eos()
  }

  pub(crate) const fn hsreqh(&self) -> &HpackStaticRequestHeaders<'uri> {
    &self.hsreqh
  }

  pub(crate) const fn hsresh(&self) -> HpackStaticResponseHeaders {
    self.hsresph
  }

  pub(crate) const fn is_over_size(&self) -> bool {
    self.is_over_size
  }

  // Authority -> Path -> Scheme: Create path buffer¹ to push everything at the end.
  // Authority -> Scheme -> Path: Push everything at path level.
  // Path -> Authority -> Scheme: Create path buffer¹ to push everything at the end.
  // Path -> Scheme -> Authority: Create path buffer¹ to push everything at the end.
  // Scheme -> Authority -> Path: Push everything at path level.
  // Scheme -> Path -> Authority: Create path buffer¹ to push everything at the end.
  //
  // ¹If path is static, then the spacing buffer isn't necessary.
  pub(crate) fn read<const IS_CLIENT: bool, const IS_TRAILER: bool>(
    data: Option<&[u8]>,
    mut fi: FrameInit,
    hp: &HttpRecvParams,
    hpack_dec: &mut HpackDecoder,
    (msg_buffer, rrb_body_start): (&mut MsgBufferString, usize),
  ) -> crate::Result<(Option<usize>, Self)> {
    if fi.stream_id.is_zero() {
      return Err(protocol_err(Http2Error::InvalidHeadersFrameZeroId));
    }

    fi.cf.only_eoh_eos_pad_pri();

    let lease = msg_buffer.lease_mut();
    let (rrb_body, rrb_headers, rrb_uri) = (&lease.body, &mut lease.headers, &mut lease.uri);
    let mut data_bytes = data.unwrap_or_else(|| rrb_body.get(rrb_body_start..).unwrap_or_default());
    let _ = trim_frame_pad(fi.cf, &mut data_bytes)?;
    trim_priority(fi.cf, &mut data_bytes);
    let mut state = State {
      authority: ArrayStrU8::new(),
      content_length: None,
      expanded_headers_len: 0,
      has_fields: false,
      is_malformed: false,
      is_over_size: false,
      max_headers_len: *Usize::from(hp.max_headers_len()),
      method: None,
      path_len: 0,
      protocol: None,
      scheme: ArrayStrU8::new(),
      static_path: None,
      status: None,
      uri_buffer_opt: if IS_TRAILER { None } else { Some(rrb_uri.reset()) },
    };

    hpack_dec.decode(data_bytes, |(hhb, name, value)| {
      state.on_header::<IS_TRAILER>(hhb, name.str(), value, rrb_headers)
    })?;

    if state.is_malformed {
      return Err(protocol_err(Http2Error::InvalidHeaderFrame));
    }
    if !IS_TRAILER {
      if IS_CLIENT {
        if state.method.is_some() || state.protocol.is_some() {
          return Err(protocol_err(Http2Error::InvalidClientHeader));
        }
      } else {
        if state.status.is_some() {
          return Err(protocol_err(Http2Error::InvalidServerHeader));
        }
        if let Some(Method::Connect) = state.method {
          if state.authority.is_empty() {
            return Err(protocol_err(Http2Error::InvalidServerHeader));
          }
        } else if state.scheme.is_empty() || state.path_len == 0 {
          return Err(protocol_err(Http2Error::InvalidServerHeader));
        }
        let Some(uri_buffer) = &mut state.uri_buffer_opt else {
          return Err(protocol_err(Http2Error::InvalidHeaderFrame));
        };
        let mut prefix = ArrayStrU8::<79>::new();
        let _rslt0 = prefix.push_str(&state.scheme);
        let _rslt1 = prefix.push_str("://");
        let _rslt2 = prefix.push_str(&state.authority);
        if let Some(path) = state.static_path {
          uri_buffer.push_str(&prefix);
          uri_buffer.push_str(path);
        } else {
          uri_buffer.insert_str(0, prefix.as_str());
        }
      }
    }

    Ok((
      state.content_length,
      Self {
        cf: fi.cf,
        hsreqh: HpackStaticRequestHeaders {
          authority: "",
          method: state.method,
          path: "",
          protocol: state.protocol,
          scheme: "",
        },
        hsresph: HpackStaticResponseHeaders { status_code: state.status },
        is_over_size: state.is_over_size,
        stream_id: fi.stream_id,
      },
    ))
  }

  pub(crate) const fn set_eoh(&mut self) {
    self.cf.set_eoh();
  }

  pub(crate) const fn set_eos(&mut self) {
    self.cf.set_eos();
  }
}

struct State<'any> {
  authority: ArrayStrU8<64>,
  content_length: Option<usize>,
  expanded_headers_len: usize,
  has_fields: bool,
  is_malformed: bool,
  is_over_size: bool,
  max_headers_len: usize,
  method: Option<Method>,
  path_len: usize,
  protocol: Option<Protocol>,
  scheme: ArrayStrU8<12>,
  static_path: Option<&'static str>,
  status: Option<StatusCode>,
  uri_buffer_opt: Option<UriReset<'any, String>>,
}

impl State<'_> {
  fn on_authority(&mut self, name: &str, value: &str) {
    push_uri(
      !self.authority.is_empty(),
      &mut self.expanded_headers_len,
      &mut self.has_fields,
      &mut self.is_malformed,
      &mut self.is_over_size,
      self.max_headers_len,
      name,
      value,
      |local_value| {
        let _ = self.authority.push_str(local_value).ok();
      },
    );
  }

  fn on_field<const IS_TRAILER: bool>(
    &mut self,
    name: &str,
    value: &str,
    rrb_headers: &mut Headers,
  ) -> crate::Result<()> {
    const FORBIDDEN: &[HeaderNameStatic] = &[
      HeaderNameStatic::CONNECTION,
      HeaderNameStatic::KEEP_ALIVE,
      HeaderNameStatic::PROXY_CONNECTION,
      HeaderNameStatic::TRANSFER_ENCODING,
      HeaderNameStatic::UPGRADE,
    ];
    let known = HeaderNameStatic::try_from(name.as_bytes()).ok();
    let is_forbidden = known.as_ref().is_some_and(|elem| FORBIDDEN.contains(elem))
      || (known == Some(HeaderNameStatic::TE) && value != "trailers");
    if is_forbidden {
      self.is_malformed = true;
    } else {
      self.has_fields = true;
      let len = decoded_header_size(name.len(), value.len());
      self.expanded_headers_len = self.expanded_headers_len.wrapping_add(len);
      self.is_over_size = self.expanded_headers_len >= self.max_headers_len;
      if !self.is_over_size {
        if known == Some(HeaderNameStatic::CONTENT_LENGTH) {
          let local_content_length = value.parse()?;
          if self.content_length.is_some_and(|el| el != local_content_length) {
            self.is_malformed = true;
          }
          self.content_length = Some(local_content_length);
        }
        rrb_headers.push(Header::new(false, IS_TRAILER, name, value))?;
      }
    }
    Ok(())
  }

  fn on_header<const IS_TRAILER: bool>(
    &mut self,
    hhb: HpackHeaderBasic,
    name: &str,
    value: &str,
    rrb_headers: &mut Headers,
  ) -> crate::Result<()> {
    if IS_TRAILER && !matches!(hhb, HpackHeaderBasic::Field) {
      self.is_malformed = true;
      return Ok(());
    }
    match hhb {
      HpackHeaderBasic::Authority => self.on_authority(name, value),
      HpackHeaderBasic::Field => self.on_field::<IS_TRAILER>(name, value, rrb_headers)?,
      HpackHeaderBasic::Method(local_method) => self.on_method(local_method, name, value),
      HpackHeaderBasic::Path => self.on_path(name, value),
      HpackHeaderBasic::Protocol(local_protocol) => self.on_protocol(local_protocol, name, value),
      HpackHeaderBasic::Scheme => self.on_scheme(name, value),
      HpackHeaderBasic::StatusCode(local_status) => self.on_status(local_status, name, value),
    }
    Ok(())
  }

  const fn on_method(&mut self, local_method: Method, name: &str, value: &str) {
    if push_enum(
      &mut self.expanded_headers_len,
      &mut self.has_fields,
      &mut self.is_malformed,
      &mut self.is_over_size,
      self.method.is_some(),
      self.max_headers_len,
      name,
      value,
    ) {
      self.method = Some(local_method);
    }
  }

  fn on_path(&mut self, name: &str, value: &str) {
    let already_has_part = self.path_len > 0;
    let max_headers_len = self.max_headers_len;
    push_uri(
      already_has_part,
      &mut self.expanded_headers_len,
      &mut self.has_fields,
      &mut self.is_malformed,
      &mut self.is_over_size,
      max_headers_len,
      name,
      value,
      |local_value| {
        self.path_len = local_value.len();
        match local_value {
          "/" => self.static_path = Some("/"),
          "/index.html" => self.static_path = Some("/index.html"),
          _ => {
            if let Some(elem) = &mut self.uri_buffer_opt {
              elem.push_str(local_value);
            }
          }
        }
      },
    );
  }

  const fn on_protocol(&mut self, local_protocol: Protocol, name: &str, value: &str) {
    if push_enum(
      &mut self.expanded_headers_len,
      &mut self.has_fields,
      &mut self.is_malformed,
      &mut self.is_over_size,
      self.protocol.is_some(),
      self.max_headers_len,
      name,
      value,
    ) {
      self.protocol = Some(local_protocol);
    }
  }

  fn on_scheme(&mut self, name: &str, value: &str) {
    push_uri(
      !self.scheme.is_empty(),
      &mut self.expanded_headers_len,
      &mut self.has_fields,
      &mut self.is_malformed,
      &mut self.is_over_size,
      self.max_headers_len,
      name,
      value,
      |local_value| {
        let _ = self.scheme.push_str(local_value).ok();
      },
    );
  }

  const fn on_status(&mut self, local_status: StatusCode, name: &str, value: &str) {
    if push_enum(
      &mut self.expanded_headers_len,
      &mut self.has_fields,
      &mut self.is_malformed,
      &mut self.is_over_size,
      self.status.is_some(),
      self.max_headers_len,
      name,
      value,
    ) {
      self.status = Some(local_status);
    }
  }
}

const fn decoded_header_size(name: usize, value: usize) -> usize {
  name.wrapping_add(value).wrapping_add(32)
}

const fn push_enum(
  expanded_headers_len: &mut usize,
  has_fields: &mut bool,
  is_malformed: &mut bool,
  is_over_size: &mut bool,
  is_some: bool,
  max_headers_len: usize,
  name: &str,
  value: &str,
) -> bool {
  if *has_fields || is_some {
    *is_malformed = true;
    false
  } else {
    let len = decoded_header_size(name.len().wrapping_add(1), value.len());
    *expanded_headers_len = expanded_headers_len.wrapping_add(len);
    *is_over_size = *expanded_headers_len >= max_headers_len;
    !*is_over_size
  }
}

fn push_uri(
  already_has_part: bool,
  expanded_headers_len: &mut usize,
  has_fields: &mut bool,
  is_malformed: &mut bool,
  is_over_size: &mut bool,
  max_headers_len: usize,
  name: &str,
  value: &str,
  cb: impl FnOnce(&str),
) {
  if *has_fields || already_has_part {
    *is_malformed = true;
  } else {
    let len = decoded_header_size(name.len().wrapping_add(1), value.len());
    *expanded_headers_len = expanded_headers_len.wrapping_add(len);
    *is_over_size = *expanded_headers_len >= max_headers_len;
    if !*is_over_size {
      cb(value);
    }
  }
}

const fn trim_priority(cf: CommonFlags, data: &mut &[u8]) {
  if cf.has_pri() {
    let [_, _, _, _, _, rest @ ..] = data else {
      return;
    };
    *data = rest;
  }
}
