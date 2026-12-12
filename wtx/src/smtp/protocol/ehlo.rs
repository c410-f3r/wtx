use crate::{
  codec::Encode,
  smtp::{
    Authentication, Capability, SmtpError, protocol::reply::Reply, smtp_cc::_SmtpCc,
    smtp_cc_wrappers::_SmtpEncodeWrapper,
  },
};

pub(crate) struct Ehlo<'any> {
  pub(crate) authentications: u64,
  pub(crate) capabilities: u32,
  pub(crate) _hostname: &'any str,
  pub(crate) _size: Option<u32>,
}

impl<'bytes> Ehlo<'bytes> {
  pub(crate) fn parse(msg: &Reply<'bytes, '_>) -> crate::Result<Self> {
    if msg.code() != 250 || msg.has_esc() {
      return Err(SmtpError::MessageIsNotEhlo.into());
    }
    let mut authentications = 0u64;
    let mut capabilities = 0u32;
    let mut lines_iter = msg.lines_str().into_iter();
    let mut _size = None;
    let _hostname = lines_iter.next().unwrap_or_default();
    for line in lines_iter {
      let mut parts = line.split_ascii_whitespace();
      let Some(keyword) = parts.next() else { continue };
      match keyword {
        "AUTH" => {
          capabilities |= u32::from(Capability::Auth);
          for mechanism in parts {
            if let Ok(elem) = Authentication::try_from(mechanism.as_bytes()) {
              authentications |= u64::from(elem);
            }
          }
        }
        "SIZE" => {
          capabilities |= u32::from(Capability::Size);
          if let Some(value) = parts.next() {
            _size = value.parse().ok();
          }
        }
        _ => {
          let Ok(elem) = Capability::try_from(keyword.as_bytes()) else {
            continue;
          };
          capabilities |= u32::from(elem);
        }
      }
    }
    Ok(Self { authentications, capabilities, _hostname, _size })
  }
}

impl Encode<_SmtpCc> for Ehlo<'_> {
  #[inline]
  fn encode(&self, _: &mut _SmtpEncodeWrapper<'_>) -> crate::Result<()> {
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use crate::{
    collections::VectorUsize,
    smtp::{
      Authentication, Capability,
      protocol::{LinesRange, ehlo::Ehlo},
      tests::build_reply,
    },
  };

  #[test]
  fn simple() {
    let mut buffer = VectorUsize::new();
    let mut lines_range = LinesRange::new();
    let reply = build_reply(
      &mut buffer,
      b"250-mail.example.com\r\n250-SIZE 999999\r\n250-AUTH PLAIN LOGIN\r\n250-PIPELINING\r\n250 STARTTLS\r\n",
      &mut lines_range
    );
    let ehlo = Ehlo::parse(&reply).unwrap();
    assert_eq!(ehlo._hostname, "mail.example.com");
    assert_eq!(ehlo._size, Some(999999));
    assert!(Authentication::Plain.has_bit(ehlo.authentications));
    assert!(Authentication::Login.has_bit(ehlo.authentications));
    assert!(Capability::Pipelining.has_bit(ehlo.capabilities));
    assert!(Capability::Size.has_bit(ehlo.capabilities));
    assert!(Capability::StartTls.has_bit(ehlo.capabilities));
  }
}
