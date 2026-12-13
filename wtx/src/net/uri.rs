use crate::{
  codec::FromRadix10 as _,
  collections::{ArrayStrU16, Clear, SingleTypeStorage, Truncate, TryExtend},
  misc::{AsciiGraphic, Lease, LeaseMut, bytes_pos1, str_split_once1, str_split1},
  net::NetError,
};
use alloc::{boxed::Box, string::String};
use core::{
  fmt::{Arguments, Debug, Display, Formatter, Write},
  ops::{Deref, DerefMut},
};

/// [Uri] with an owned array.
pub type UriArrayString<const N: usize> = Uri<ArrayStrU16<N>>;
/// [Uri] with an owned string.
pub type UriBox = Uri<Box<str>>;
/// [Uri] with an owned string.
pub type UriCow<'uri> = Uri<alloc::borrow::Cow<'uri, str>>;
/// [Uri] with a string reference.
pub type UriRef<'uri> = Uri<&'uri str>;
/// [Uri] with a dynamic owned string.
pub type UriString = Uri<String>;

/// A Uniform Resource Identifier (URI) is a unique sequence of characters that identifies an
/// abstract or physical resource. This specific structure is used for identification purposes.
///
/// ```txt
/// foo://user:password@hostname:80/path?query=value#hash
/// ```
//
// foo:// | user:password@hostname:80 | /path | ?query=value | #hash |
//        |                           |       |              |       |
//        |                           |       |              |       |-> initial_len
//        |                           |       |              |
//        |                           |       |              |---------> fragment_start
//        |                           |       |
//        |                           |       |------------------------> query_start
//        |                           |
//        |                           |--------------------------------> href_start
//        |
//        |------------------------------------------------------------> authority_start
#[derive(Clone, Copy, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Uri<S>
where
  S: ?Sized,
{
  authority_start: u8,
  fragment_start: u16,
  href_start: u8,
  initial_len: u16,
  port: Option<u16>,
  query_start: u16,
  uri: S,
}

impl<S> Uri<S>
where
  S: Lease<str>,
{
  pub(crate) const fn empty(uri: S) -> Self {
    Self {
      authority_start: 0,
      fragment_start: 0,
      href_start: 0,
      initial_len: 0,
      port: None,
      query_start: 0,
      uri,
    }
  }

  /// Analyzes the provided `uri` to create a new instance.
  #[inline]
  pub fn new(uri: S) -> Self {
    let mut this = Self::empty(uri);
    this.process();
    this
  }

  /// Full URI string
  #[inline]
  pub fn as_str(&self) -> &str {
    self.uri.lease()
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.2>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.authority(), "user:password@hostname:80");
  /// ```
  #[inline]
  pub fn authority(&self) -> &str {
    self.uri.lease().get(self.authority_start.into()..self.href_start.into()).unwrap_or_default()
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.5>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.fragment(), "#hash");
  /// ```
  #[inline]
  pub fn fragment(&self) -> &str {
    self.uri.lease().get(self.fragment_start.into()..).unwrap_or_default()
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.2.2>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.host(), "hostname:80");
  /// ```
  #[inline]
  pub fn host(&self) -> &str {
    let authority = self.authority();
    if let Some(elem) = str_split_once1(authority, AsciiGraphic::AT) { elem.1 } else { authority }
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.2.2>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.hostname(), "hostname");
  /// ```
  #[inline]
  pub fn hostname(&self) -> &str {
    let host = self.host();
    str_split_once1(host, AsciiGraphic::COLON).map_or(host, |el| el.0)
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.2.2>
  ///
  /// Returns the hostname with a zeroed port if [`Self::port`] is [`Option::None`].
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.hostname_with_implied_port(), ("hostname", 80));
  /// ```
  #[inline]
  pub fn hostname_with_implied_port(&self) -> (&str, u16) {
    (self.hostname(), self.port().unwrap_or_default())
  }

  /// Unwraps the underlying backing string
  #[inline]
  pub fn into_inner(self) -> S {
    self.uri
  }

  /// Returns the number of characters.
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.len(), 53);
  /// ```
  #[inline]
  pub fn len(&self) -> usize {
    self.uri.lease().len()
  }

  /// Everything before path
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.origin(), "foo://user:password@hostname:80");
  /// ```
  #[inline]
  pub fn origin(&self) -> &str {
    self.uri.lease().get(..self.href_start.into()).unwrap_or_default()
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.2.1>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.password(), "password");
  /// ```
  #[inline]
  pub fn password(&self) -> &str {
    if let Some(elem) = str_split_once1(self.userinfo(), AsciiGraphic::COLON) { elem.1 } else { "" }
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.3>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.path(), "/path");
  /// ```
  #[inline]
  pub fn path(&self) -> &str {
    self.uri.lease().get(self.href_start.into()..self.query_start.into()).unwrap_or_default()
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.2.3>
  ///
  /// Returns [`Option::None`] if the port couldn't be evaluated based on the schema or based on
  /// an explicit `... :SOME_NUMBER ...` declaration.
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.port(), Some(80));
  /// ```
  #[inline]
  pub const fn port(&self) -> Option<u16> {
    self.port
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.4>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.query(), "?query=value");
  /// ```
  #[inline]
  pub fn query(&self) -> &str {
    self.uri.lease().get(self.query_start.into()..self.fragment_start.into()).unwrap_or_default()
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.4>
  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.5>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.query_and_fragment(), "?query=value#hash");
  /// ```
  #[inline]
  pub fn query_and_fragment(&self) -> &str {
    self.uri.lease().get(self.query_start.into()..).unwrap_or_default()
  }

  /// Iterator that returns the key/value pairs of a query, if any.
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// let mut iter = uri.query_params();
  /// assert_eq!(iter.next(), Some(("query", "value")));
  /// assert_eq!(iter.next(), None);
  /// ```
  #[inline]
  pub fn query_params(&self) -> impl Iterator<Item = (&str, &str)> {
    let str = self.query().get(1..).unwrap_or_default();
    str_split1(str, AsciiGraphic::AMPERSAND)
      .filter_map(|el| str_split_once1(el, AsciiGraphic::EQUAL))
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-4.2>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.relative_reference(), "/path?query=value#hash");
  /// ```
  #[inline]
  pub fn relative_reference(&self) -> &str {
    if let Some(elem) = self.uri.lease().get(self.href_start.into()..) {
      return elem;
    }
    ""
  }

  /// Like [`Self::relative_reference`] with the additional feature of returning `/` if empty.
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("");
  /// assert_eq!(uri.relative_reference_slash(), "/");
  /// ```
  #[inline]
  pub fn relative_reference_slash(&self) -> &str {
    let relative_reference = self.relative_reference();
    if relative_reference.is_empty() { "/" } else { relative_reference }
  }

  /// <https://datatracker.ietf.org/doc/html/rfc3986#section-3.1>
  ///
  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.scheme(), "foo");
  /// ```
  #[inline]
  pub fn scheme(&self) -> &str {
    self
      .authority_start
      .checked_sub(3)
      .and_then(|idx| self.uri.lease().get(..idx.into()))
      .unwrap_or_default()
  }

  /// See [`UriRef`].
  #[inline]
  pub fn to_ref(&self) -> UriRef<'_> {
    UriRef {
      authority_start: self.authority_start,
      fragment_start: self.fragment_start,
      href_start: self.href_start,
      initial_len: self.initial_len,
      port: self.port,
      query_start: self.query_start,
      uri: self.uri.lease(),
    }
  }

  /// See [`UriString`].
  #[inline]
  pub fn to_string(&self) -> UriString {
    UriString {
      authority_start: self.authority_start,
      fragment_start: self.fragment_start,
      href_start: self.href_start,
      initial_len: self.initial_len,
      port: self.port,
      query_start: self.query_start,
      uri: self.uri.lease().into(),
    }
  }

  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.user(), "user");
  /// let uri = wtx::net::Uri::new("foo://user@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.user(), "user");
  /// ```
  #[inline]
  pub fn user(&self) -> &str {
    let userinfo = self.userinfo();
    str_split_once1(userinfo, AsciiGraphic::COLON).map_or(userinfo, |elem| elem.0)
  }

  /// ```rust
  /// let uri = wtx::net::Uri::new("foo://user:password@hostname:80/path?query=value#hash");
  /// assert_eq!(uri.userinfo(), "user:password");
  /// ```
  #[inline]
  pub fn userinfo(&self) -> &str {
    if let Some(elem) = str_split_once1(self.authority(), AsciiGraphic::AT) { elem.0 } else { "" }
  }

  fn process(&mut self) {
    let Self {
      authority_start: this_authority_start,
      fragment_start: this_fragment_start,
      href_start: this_href_start,
      initial_len: this_initial_len,
      port: this_port,
      query_start: this_query_start,
      uri: this_uri,
    } = self;
    let indices = Self::process_indices(this_uri.lease());
    let (initial_len, authority_start, href_start, query_start, fragment_start) = indices;
    *this_authority_start = authority_start;
    *this_fragment_start = fragment_start;
    *this_href_start = href_start;
    *this_initial_len = initial_len;
    *this_port = Self::process_port(this_uri.lease().get(..href_start.into()));
    *this_query_start = query_start;
  }

  fn process_indices(uri: &str) -> (u16, u8, u8, u16, u16) {
    let initial_len = uri.len().try_into().unwrap_or(u16::MAX);
    let valid_uri = uri.get(..initial_len.into()).unwrap_or_default();
    let authority_start: u8 = valid_uri
      .match_indices("://")
      .next()
      .and_then(|(element, _)| element.wrapping_add(3).try_into().ok())
      .unwrap_or(0);
    let href_start = {
      let after_authority = valid_uri.get(authority_start.into()..).unwrap_or_default();
      bytes_pos1(after_authority, b'/')
        .and_then(|idx| usize::from(authority_start).wrapping_add(idx).try_into().ok())
        .unwrap_or_else(|| initial_len.try_into().unwrap_or_default())
    };
    let query_start = {
      let after_href = valid_uri.get(usize::from(href_start)..).unwrap_or_default();
      bytes_pos1(after_href, b'?')
        .and_then(|idx| usize::from(href_start).wrapping_add(idx).try_into().ok())
        .unwrap_or(initial_len)
    };
    let fragment_start = {
      let after_path = uri.get(query_start.into()..).unwrap_or_default();
      bytes_pos1(after_path, b'#')
        .and_then(|idx| usize::from(query_start).wrapping_add(idx).try_into().ok())
        .unwrap_or(initial_len)
    };
    (initial_len, authority_start, href_start, query_start, fragment_start)
  }

  fn process_port(str: Option<&str>) -> Option<u16> {
    match str.map(str::as_bytes) {
      Some([.., b':', b0, b1]) => u16::from_radix_10(&[*b0, *b1]).ok(),
      Some([.., b':', b0, b1, b2]) => u16::from_radix_10(&[*b0, *b1, *b2]).ok(),
      Some([.., b':', b0, b1, b2, b3]) => u16::from_radix_10(&[*b0, *b1, *b2, *b3]).ok(),
      Some([.., b':', b0, b1, b2, b3, b4]) => u16::from_radix_10(&[*b0, *b1, *b2, *b3, *b4]).ok(),
      Some([b'h', b't', b't', b'p', b's', ..] | [b'w', b's', b's', ..]) => Some(443),
      Some([b'h', b't', b't', b'p', ..] | [b'w', b's', ..]) => Some(80),
      Some([b'm', b'y', b's', b'q', b'l', ..]) => Some(3306),
      Some(
        [b'p', b'o', b's', b't', b'g', b'r', b'e', b's', b'q', b'l', ..]
        | [b'p', b'o', b's', b't', b'g', b'r', b'e', b's', ..],
      ) => Some(5432),
      Some([b's', b'm', b't', b'p', b's', ..]) => Some(465),
      Some([b's', b'm', b't', b'p', ..]) => Some(25),
      _ => None,
    }
  }
}

impl<S> Uri<S>
where
  S: Clear + Lease<str>,
{
  /// Clears the internal storage and makes room for a new base URI.
  #[inline]
  pub fn reset(&mut self) -> UriReset<'_, S> {
    self.uri.clear();
    UriReset(self)
  }
}

impl<S> Uri<S>
where
  S: LeaseMut<str> + Truncate + TryExtend<(u8, usize)>,
{
  /// Allows the usage of the internal buffer to perform arbitrary operations.
  #[inline]
  pub fn buffer<R>(
    &mut self,
    additional: usize,
    cb: impl FnOnce(&mut [u8]) -> R,
  ) -> crate::Result<R> {
    let idx = self.uri.lease().len();
    self.uri.try_extend((0, additional))?;
    let buffer = self.uri.lease_mut().get_mut(idx..).unwrap_or_default();
    // SAFETY: These bytes will be erased in `truncate`, as such, it doesn't matter.
    let buffer_bytes = unsafe { buffer.as_bytes_mut() };
    let rslt = cb(buffer_bytes);
    if let Some(elem) = buffer_bytes.first_mut() {
      *elem = 0;
    }
    self.uri.truncate(idx);
    Ok(rslt)
  }
}

impl<S> Uri<S>
where
  for<'any> S: Lease<str> + Truncate + TryExtend<&'any str> + Write,
{
  /// Pushes an additional path only if there is no query.
  #[inline]
  pub fn push_path(&mut self, args: Arguments<'_>) -> crate::Result<()> {
    if self.uri.lease().len() != usize::from(self.initial_len) {
      return Err(NetError::UriPathCanNotBeOverwritten.into());
    }
    let prev = self.uri.lease().len();
    self.uri.write_fmt(args)?;
    let diff = self.uri.lease().len().wrapping_sub(prev).try_into().unwrap_or(u16::MAX);
    self.query_start = self.query_start.wrapping_add(diff);
    self.fragment_start = self.fragment_start.wrapping_add(diff);
    Ok(())
  }

  /// Starts the query writer with an initial `?param=value`.
  #[inline]
  pub fn query_writer<ELEM>(
    &mut self,
    param: &str,
    value: ELEM,
  ) -> crate::Result<QueryWriter<'_, S>>
  where
    ELEM: Display,
  {
    if !self.query_and_fragment().is_empty() {
      return Err(NetError::UriQueryCanNotBeOverwritten.into());
    }
    QueryWriter { string: &mut self.uri }.do_write::<_, true>(param, value)
  }

  /// Starts the query writer with an initial `param=value0,value1,value2...`.
  #[inline]
  pub fn query_writer_many<ELEM>(
    &mut self,
    param: &str,
    value: impl IntoIterator<Item = ELEM>,
  ) -> crate::Result<QueryWriter<'_, S>>
  where
    ELEM: Display,
  {
    if !self.query_and_fragment().is_empty() {
      return Err(NetError::UriQueryCanNotBeOverwritten.into());
    }
    QueryWriter { string: &mut self.uri }.do_write_many::<_, true>(param, value, ["", ",", ""])
  }

  /// Starts the query writer with an initial `param={begin}value0{sep}value1{sep}value2{sep}...valueN{end}`
  #[inline]
  pub fn query_writer_many_custom<ELEM>(
    &mut self,
    param: &str,
    value: impl IntoIterator<Item = ELEM>,
    [begin, sep, end]: [&str; 3],
  ) -> crate::Result<QueryWriter<'_, S>>
  where
    ELEM: Display,
  {
    if !self.query_and_fragment().is_empty() {
      return Err(NetError::UriQueryCanNotBeOverwritten.into());
    }
    QueryWriter { string: &mut self.uri }.do_write_many::<_, true>(param, value, [begin, sep, end])
  }

  /// Truncates the internal storage with the length of the base URI created in this instance.
  #[inline]
  pub fn truncate_with_initial_len(&mut self) {
    self.uri.truncate(self.initial_len.into());
    self.query_start = self.query_start.min(self.initial_len);
  }
}

impl<S> Clear for Uri<S>
where
  S: Clear,
{
  #[inline]
  fn clear(&mut self) {
    let Self { authority_start, fragment_start, href_start, initial_len, port, query_start, uri } =
      self;
    *authority_start = 0;
    *fragment_start = 0;
    *href_start = 0;
    *initial_len = 0;
    *port = None;
    *query_start = 0;
    uri.clear();
  }
}

impl<S> Lease<Uri<S>> for Uri<S> {
  #[inline]
  fn lease(&self) -> &Uri<S> {
    self
  }
}

impl<S> LeaseMut<Uri<S>> for Uri<S> {
  #[inline]
  fn lease_mut(&mut self) -> &mut Uri<S> {
    self
  }
}

impl<S> SingleTypeStorage for Uri<S> {
  type Item = S;
}

impl<S> Debug for Uri<S>
where
  S: Lease<str>,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(self.as_str())
  }
}

impl<S> Display for Uri<S>
where
  S: Lease<str>,
{
  #[inline]
  fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
    f.write_str(self.as_str())
  }
}

impl<S> From<S> for Uri<S>
where
  S: Lease<str>,
{
  #[inline]
  fn from(value: S) -> Self {
    Self::new(value)
  }
}

/// Returned by the [`Uri::reset`] method.
#[derive(Debug)]
pub struct UriReset<'uri, S>(&'uri mut Uri<S>)
where
  S: Lease<str>;

impl<S> Deref for UriReset<'_, S>
where
  S: Lease<str>,
{
  type Target = S;

  #[inline]
  fn deref(&self) -> &Self::Target {
    &self.0.uri
  }
}

impl<S> DerefMut for UriReset<'_, S>
where
  S: Lease<str>,
{
  #[inline]
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0.uri
  }
}

impl<S> Drop for UriReset<'_, S>
where
  S: Lease<str>,
{
  #[inline]
  fn drop(&mut self) {
    self.0.process();
  }
}

/// URL query writer.
#[derive(Debug)]
pub struct QueryWriter<'str, S> {
  string: &'str mut S,
}

impl<S> QueryWriter<'_, S>
where
  S: Lease<str> + Write,
{
  /// Writes `?param=value` or `&param=value`.
  #[inline]
  pub fn write<T>(self, param: &str, value: T) -> crate::Result<Self>
  where
    T: Display,
  {
    self.do_write::<_, false>(param, value)
  }

  /// Writes `param=value0,value1,value2...`
  #[inline]
  pub fn write_many<ELEM>(
    self,
    param: &str,
    value: impl IntoIterator<Item = ELEM>,
  ) -> crate::Result<Self>
  where
    ELEM: Display,
  {
    self.do_write_many::<_, false>(param, value, ["", ",", ""])
  }

  /// Writes `param={begin}value0{sep}value1{sep}value2{sep}...valueN{end}`
  #[inline]
  pub fn write_many_custom<ELEM>(
    self,
    param: &str,
    value: impl IntoIterator<Item = ELEM>,
    [begin, sep, end]: [&str; 3],
  ) -> crate::Result<Self>
  where
    ELEM: Display,
  {
    self.do_write_many::<_, false>(param, value, [begin, sep, end])
  }

  fn do_write<T, const IS_INITIAL: bool>(self, param: &str, value: T) -> crate::Result<Self>
  where
    T: Display,
  {
    if IS_INITIAL {
      self.string.write_fmt(format_args!("?{param}={value}"))?;
    } else {
      self.string.write_fmt(format_args!("&{param}={value}"))?;
    }
    Ok(self)
  }

  fn do_write_many<ELEM, const IS_INITIAL: bool>(
    self,
    param: &str,
    value: impl IntoIterator<Item = ELEM>,
    [begin, sep, end]: [&str; 3],
  ) -> crate::Result<Self>
  where
    ELEM: Display,
  {
    let mut iter = value.into_iter();
    let Some(first) = iter.next() else {
      return Ok(self);
    };
    if IS_INITIAL {
      self.string.write_fmt(format_args!("?{param}={begin}{first}"))?;
    } else {
      self.string.write_fmt(format_args!("&{param}={begin}{first}"))?;
    }
    for elem in iter {
      self.string.write_fmt(format_args!("{sep}{elem}"))?;
    }
    self.string.write_fmt(format_args!("{end}"))?;
    Ok(self)
  }
}

#[cfg(test)]
mod tests {
  use crate::{collections::Clear, net::UriString};

  #[test]
  fn dynamic_methods_have_correct_behavior() {
    let mut uri = UriString::new("http://dasdas.com/rewqd".into());
    uri.push_path(format_args!("/tretre")).unwrap();
    assert_eq!(uri.scheme(), "http");
    assert_eq!(uri.path(), "/rewqd/tretre");
    assert_eq!(uri.query(), "");
    assert_eq!(uri.fragment(), "");
    assert_eq!(uri.query_and_fragment(), "");
    assert_eq!(uri.as_str(), "http://dasdas.com/rewqd/tretre");
    uri.truncate_with_initial_len();
    assert_eq!(uri.scheme(), "http");
    assert_eq!(uri.path(), "/rewqd");
    assert_eq!(uri.query(), "");
    assert_eq!(uri.fragment(), "");
    assert_eq!(uri.query_and_fragment(), "");
    assert_eq!(uri.as_str(), "http://dasdas.com/rewqd");
    uri.clear();
    assert_eq!(uri.scheme(), "");
    assert_eq!(uri.path(), "");
    assert_eq!(uri.query(), "");
    assert_eq!(uri.fragment(), "");
    assert_eq!(uri.query_and_fragment(), "");
    assert_eq!(uri.as_str(), "");
  }

  #[test]
  fn ip() {
    let uri = UriString::new("http://127.0.0.1/foo".into());
    assert_eq!(uri.host(), "127.0.0.1");
    assert_eq!(uri.hostname(), "127.0.0.1");
  }

  #[test]
  fn multiple_question_markets() {
    let uri = UriString::new("http://example.com/path?key=value?1".into());
    assert_eq!(uri.path(), "/path");
    assert_eq!(uri.query(), "?key=value?1");
  }
}
