use crate::{
  collections::SingleTypeStorage,
  misc::{Lease, bytes_split2_indices},
  smtp::SmtpError,
};

/// Message
#[derive(Debug)]
pub struct Message<V>
where
  V: SingleTypeStorage,
{
  from: V::Item,
  html_body: Option<V::Item>,
  subject: V::Item,
  text_body: Option<V::Item>,
  to: V,
}

impl<V> Message<V>
where
  V: Lease<[V::Item]> + SingleTypeStorage,
  V::Item: Lease<str>,
{
  /// Validates all associated parameters
  #[inline]
  pub fn new(
    from: V::Item,
    html_body: Option<V::Item>,
    subject: V::Item,
    text_body: Option<V::Item>,
    to: V,
  ) -> crate::Result<Self> {
    if html_body.is_none() && text_body.is_none() {
      return Err(SmtpError::MessageBodyIsNotSet.into());
    }
    if to.lease().is_empty() {
      return Err(SmtpError::MessageToIsEmpty.into());
    }
    validate_message_field(from.lease())?;
    validate_message_field(subject.lease())?;
    for recipient in to.lease() {
      validate_message_field(recipient.lease())?;
    }
    Ok(Self { from, html_body, subject, text_body, to })
  }

  /// From
  #[inline]
  pub const fn from(&self) -> &V::Item {
    &self.from
  }

  /// HTML body.
  #[inline]
  pub const fn html_body(&self) -> Option<&V::Item> {
    self.html_body.as_ref()
  }

  /// Subject
  #[inline]
  pub const fn subject(&self) -> &V::Item {
    &self.subject
  }

  /// Plain-text body.
  #[inline]
  pub const fn text_body(&self) -> Option<&V::Item> {
    self.text_body.as_ref()
  }

  /// To
  #[inline]
  pub const fn to(&self) -> &V {
    &self.to
  }
}

fn validate_message_field(field: &str) -> crate::Result<()> {
  if bytes_split2_indices(field.as_bytes(), *b"\r\n").next().is_some() {
    return Err(SmtpError::InvalidMessageField.into());
  }
  Ok(())
}
