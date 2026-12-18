use crate::{collections::ShortStrU8, http::HttpError, misc::Lease};
use core::str;

/// HTTP header name backed by a static string.
pub type HeaderNameStatic = HeaderName<ShortStrU8<'static>>;
/// HTTP header name backed by a string.
pub type HeaderNameStr<'str> = HeaderName<ShortStrU8<'str>>;

/// HTTP header name
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct HeaderName<S>(S);

impl<S> HeaderName<S>
where
  S: Lease<str>,
{
  /// New instance that checks if `data` contains valid HTTP/2+ characters.
  #[inline]
  pub fn new(data: S) -> crate::Result<Self> {
    let _ = check_header_name(data.lease().as_bytes())?;
    Ok(HeaderName(data))
  }

  /// New generic instance that doesn't verify `data`.
  ///
  /// # UNCHECKED
  ///
  /// `WTX` does not rely on invariants for this specific structure and as a result, the
  /// introduction of `unsafe` would create unnecessary weight.
  #[inline]
  pub const fn new_unchecked(data: S) -> Self {
    Self(data)
  }

  /// Generic type content in string form
  #[inline]
  pub fn as_str(&self) -> HeaderName<&str> {
    HeaderName(self.0.lease())
  }

  /// Generic type content in bytes form
  #[inline]
  pub fn bytes(&self) -> &[u8] {
    self.0.lease().as_bytes()
  }

  /// Generic type content.
  #[inline]
  pub const fn data(&self) -> &S {
    &self.0
  }

  /// Owned version of [`Self::data`].
  #[inline]
  pub fn into_data(self) -> S {
    self.0
  }

  /// Generic type content in string form
  #[inline]
  pub fn str(&self) -> &str {
    self.0.lease()
  }
}

impl<'data, S> HeaderName<S>
where
  S: TryFrom<&'data str>,
  crate::Error: From<S::Error>,
{
  /// Tries to create an instance from raw bytes that have an associated lifetime.
  #[inline]
  pub fn from_bytes(data: &'data [u8]) -> crate::Result<Self> {
    Ok(Self(check_header_name(data)?.try_into()?))
  }
}

impl<'hn> From<HeaderName<&'hn str>> for HeaderName<&'hn [u8]> {
  #[inline]
  fn from(from: HeaderName<&'hn str>) -> Self {
    Self(from.0.as_bytes())
  }
}

#[inline]
fn check_header_name(data: &[u8]) -> crate::Result<&str> {
  static ALLOWED: &[u8; 256] = &[
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, b'!', 0, b'#', b'$', b'%', b'&', b'\'', 0, 0, b'*', b'+', 0, b'-', b'.', 0, b'0', b'1',
    b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, b'^', b'_', b'`', b'a', b'b', b'c',
    b'd', b'e', b'f', b'g', b'h', b'i', b'j', b'k', b'l', b'm', b'n', b'o', b'p', b'q', b'r', b's',
    b't', b'u', b'v', b'w', b'x', b'y', b'z', 0, b'|', 0, b'~', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  ];

  let verifying_data = if let [b':', rest @ ..] = data { rest } else { data };
  #[expect(
    clippy::indexing_slicing,
    reason = "An array of 256 elements will never panic with a 0..255 index"
  )]
  for idx in verifying_data {
    if ALLOWED[usize::from(*idx)] == 0 {
      return Err(crate::Error::Http(HttpError::InvalidHttp2pContent));
    }
  }
  // SAFETY: `TABLE` is a subset of ASCII
  unsafe { Ok(str::from_utf8_unchecked(data)) }
}

macro_rules! create_statics {
  (
    $(
      $(#[$mac:meta])*
      $name:ident = $value:literal;
    )*
  ) => {
    impl HeaderNameStatic {
      $(
        $(#[$mac])*
        #[doc = $value]
        // SAFETY: All variants are <= 255 and have valid HTTP/2 ASCII characters.
        pub const $name: Self = Self::new_unchecked(ShortStrU8::new_truncated_u8($value));
      )*
    }

    impl<'bytes> TryFrom<&'bytes [u8]> for HeaderNameStatic {
      type Error = HttpError;

      #[inline]
      fn try_from(from: &'bytes [u8]) -> Result<Self, Self::Error> {
        $( const $name: &[u8] = $value.as_bytes(); )*
        Ok(match from {
          $( $name => Self::$name, )*
          _ => return Err(HttpError::UnknownStaticHeaderName {
            length: from.len().try_into().unwrap_or(u32::MAX)
          })
        })
      }
    }
  };
}

create_statics! {
  ACCEPT = "accept";
  ACCEPT_CHARSET = "accept-charset";
  ACCEPT_ENCODING = "accept-encoding";
  ACCEPT_LANGUAGE = "accept-language";
  ACCEPT_RANGES = "accept-ranges";
  ACCESS_CONTROL_ALLOW_CREDENTIALS = "access-control-allow-credentials";
  ACCESS_CONTROL_ALLOW_HEADERS = "access-control-allow-headers";
  ACCESS_CONTROL_ALLOW_METHODS = "access-control-allow-methods";
  ACCESS_CONTROL_ALLOW_ORIGIN = "access-control-allow-origin";
  ACCESS_CONTROL_EXPOSE_HEADERS = "access-control-expose-headers";
  ACCESS_CONTROL_MAX_AGE = "access-control-max-age";
  ACCESS_CONTROL_REQUEST_HEADERS = "access-control-request-headers";
  ACCESS_CONTROL_REQUEST_METHOD = "access-control-request-method";
  AGE = "age";
  ALLOW = "allow";
  AUTHORIZATION = "authorization";
  CACHE_CONTROL = "cache-control";
  CLEAR_SITE_DATA = "clear-site-data";
  CONNECTION = "connection";
  CONTENT_DISPOSITION = "content-disposition";
  CONTENT_ENCODING = "content-encoding";
  CONTENT_LANGUAGE = "content-language";
  CONTENT_LENGTH = "content-length";
  CONTENT_LOCATION = "content-location";
  CONTENT_MD5 = "content-md5";
  CONTENT_RANGE = "content-range";
  CONTENT_TYPE = "content-type";
  COOKIE = "cookie";
  DATE = "date";
  ETAG = "etag";
  EXPECT = "expect";
  EXPIRES = "expires";
  FORWARDED = "forwarded";
  FROM = "from";
  HOST = "host";
  IF_MATCH = "if-match";
  IF_MODIFIED_SINCE = "if-modified-since";
  IF_NONE_MATCH = "if-none-match";
  IF_RANGE = "if-range";
  IF_UNMODIFIED_SINCE = "if-unmodified-since";
  KEEP_ALIVE = "keep-alive";
  LAST_MODIFIED = "last-modified";
  LINK = "link";
  LOCATION = "location";
  MAX_FORWARDS = "max-forwards";
  ORIGIN = "origin";
  PRAGMA = "pragma";
  PROXY_AUTHENTICATE = "proxy-authenticate";
  PROXY_AUTHORIZATION = "proxy-authorization";
  PROXY_CONNECTION = "proxy-connection";
  RANGE = "range";
  REFERER = "referer";
  REFRESH = "refresh";
  RETRY_AFTER = "retry-after";
  SEC_WEBSOCKET_ACCEPT = "sec-websocket-accept";
  SEC_WEBSOCKET_EXTENSIONS = "sec-websocket-extensions";
  SEC_WEBSOCKET_KEY = "sec-websocket-key";
  SEC_WEBSOCKET_VERSION = "sec-websocket-version";
  SERVER = "server";
  SERVER_TIMING = "server-timing";
  SET_COOKIE = "set-cookie";
  SOURCE_MAP = "sourcemap";
  STRICT_TRANSPORT_SECURITY = "strict-transport-security";
  TE = "te";
  TIMING_ALLOW_ORIGIN = "timing-allow-origin";
  TRACEPARENT = "traceparent";
  TRAILER = "trailer";
  TRANSFER_ENCODING = "transfer-encoding";
  UPGRADE = "upgrade";
  USER_AGENT = "user-agent";
  VARY = "vary";
  VIA = "via";
  WARNING = "warning";
  WWW_AUTHENTICATE = "www-authenticate";
  X_CSRF_TOKEN = "x-csrf-token";
  X_SESSION_ERROR_TYPE = "x-session-error-type";
}
