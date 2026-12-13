use crate::{
  collections::SingleTypeStorage,
  misc::Lease,
  smtp::{Message, SmtpError},
};

/// Message Builder
#[derive(Debug)]
pub struct MessageBuilder<V>
where
  V: SingleTypeStorage,
{
  from: Option<V::Item>,
  html_body: Option<V::Item>,
  subject: Option<V::Item>,
  text_body: Option<V::Item>,
  to: Option<V>,
}

impl<'any> MessageBuilder<&'any [&'any str]> {
  /// New instance without any parameter.
  #[inline]
  pub const fn new() -> Self {
    Self { from: None, html_body: None, subject: None, text_body: None, to: None }
  }
}

impl<V> MessageBuilder<V>
where
  V: Lease<[V::Item]> + SingleTypeStorage,
  V::Item: Lease<str>,
{
  /// Sets the sender.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_from<T>(self, from: T) -> crate::Result<Self>
  where
    T: TryInto<V::Item>,
    crate::Error: From<T::Error>,
  {
    Ok(Self {
      text_body: self.text_body,
      from: Some(from.try_into()?),
      html_body: self.html_body,
      subject: self.subject,
      to: self.to,
    })
  }

  /// Sets the HTML body.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_html_body<T>(self, html_body: T) -> crate::Result<Self>
  where
    T: TryInto<V::Item>,
    crate::Error: From<T::Error>,
  {
    Ok(Self {
      text_body: self.text_body,
      from: self.from,
      html_body: Some(html_body.try_into()?),
      subject: self.subject,
      to: self.to,
    })
  }

  /// Sets the subject.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_subject<T>(self, subject: T) -> crate::Result<Self>
  where
    T: TryInto<V::Item>,
    crate::Error: From<T::Error>,
  {
    Ok(Self {
      text_body: self.text_body,
      from: self.from,
      html_body: self.html_body,
      subject: Some(subject.try_into()?),
      to: self.to,
    })
  }

  /// Sets the plain-text body.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_text_body<T>(self, text_body: T) -> crate::Result<Self>
  where
    T: TryInto<V::Item>,
    crate::Error: From<T::Error>,
  {
    Ok(Self {
      from: self.from,
      html_body: self.html_body,
      subject: self.subject,
      text_body: Some(text_body.try_into()?),
      to: self.to,
    })
  }

  /// Sets the recipients.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_to<T>(self, to: T) -> crate::Result<MessageBuilder<T>>
  where
    T: SingleTypeStorage,
    V::Item: TryInto<T::Item>,
    crate::Error: From<<V::Item as TryInto<T::Item>>::Error>,
  {
    Ok(MessageBuilder {
      text_body: self.text_body.map(TryInto::try_into).transpose()?,
      from: self.from.map(TryInto::try_into).transpose()?,
      html_body: self.html_body.map(TryInto::try_into).transpose()?,
      subject: self.subject.map(TryInto::try_into).transpose()?,
      to: Some(to),
    })
  }

  /// Converts itself to [`Message`].
  #[inline]
  pub fn build(self) -> crate::Result<Message<V>> {
    let Self { text_body, from, html_body, subject, to } = self;
    let actual_from = from.ok_or(SmtpError::MessageFromIsNotSet)?;
    let actual_subject = subject.ok_or(SmtpError::MessageSubjectIsNotSet)?;
    let actual_to = to.ok_or(SmtpError::MessageToIsNotSet)?;
    Message::new(actual_from, html_body, actual_subject, text_body, actual_to)
  }
}

impl Default for MessageBuilder<&'static [&'static str]> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}
