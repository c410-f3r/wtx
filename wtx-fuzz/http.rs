//! HTTP

#![no_main]

use wtx::{
  collections::VectorUsize,
  http::{HeaderName, KnownHeaderName, Method, Protocol, Version, cookie::CookieStr},
  misc::from_utf8_basic,
};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
  // Generic
  {
    let _rslt0 = Method::from_canonical_bytes(data);
    let _rslt1 = Protocol::from_canonical_bytes(data);
    let _rslt2 = Version::try_from(data);
    let _rslt3 = KnownHeaderName::try_from(data);
    let _rslt4 = HeaderName::from_checked_bytes(data);
  }

  // Cookie
  {
    if let Ok(input) = from_utf8_basic(data) {
      let mut buffer = VectorUsize::new();
      let _rslt = CookieStr::parse(&mut buffer, input);
    }
  }
});
