use crate::{
  codec::{
    Base64Alphabet, base64_decode, encode_base64_into_buffer, encode_base64_many_into_buffer,
  },
  collections::{ArrayVectorCopy, ShortBoxStrU8, VectorUsize},
  misc::{Either, Lease, SensitiveBytes},
  net::{Stream, StreamWriter as _},
  secret::SecretStr,
  smtp::{
    Authentication, BUFFER_INCREMENT_LEN, Credentials, SmtpClient, SmtpError,
    protocol::{LinesRange, ehlo::Ehlo, reply::Reply},
  },
  tls::{TlsCtx, TlsStream},
};

/// SMTP client builder
#[derive(Debug)]
pub struct SmtpClientBuilder<SECRET, STREAM, STRING, TCX> {
  buffer: VectorUsize<u8>,
  credentials: Credentials<SECRET, STRING>,
  has_credentials: bool,
  helo_name: Either<&'static str, ShortBoxStrU8>,
  stream: TlsStream<STREAM, TCX, true>,
}

impl<STREAM, TCX> SmtpClientBuilder<SecretStr, STREAM, &'static str, TCX> {
  /// New instance from a generic stream while the remaining fields get a default value.
  #[inline]
  pub fn from_stream(stream: TlsStream<STREAM, TCX, true>) -> crate::Result<Self> {
    const DEFAULT_HELO_NAME: &str = "[127.0.0.1]";
    #[cfg(feature = "std")]
    let helo_name = if let Ok(elem) = std::net::hostname()?.into_string() {
      Either::Right(elem.try_into()?)
    } else {
      Either::Left(DEFAULT_HELO_NAME)
    };
    #[cfg(not(feature = "std"))]
    let helo_name = Either::Left(DEFAULT_HELO_NAME);
    Ok(Self {
      buffer: VectorUsize::new(),
      credentials: Credentials::Plain { username: "", password: SecretStr::default() },
      has_credentials: false,
      helo_name,
      stream,
    })
  }
}

impl<SECRET, STREAM, STRING, TCX> SmtpClientBuilder<SECRET, STREAM, STRING, TCX> {
  /// Sets the credentials for authentication.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_credentials<_SECRET, _STRING>(
    self,
    credentials: Credentials<_SECRET, _STRING>,
  ) -> SmtpClientBuilder<_SECRET, STREAM, _STRING, TCX> {
    SmtpClientBuilder {
      buffer: self.buffer,
      credentials,
      has_credentials: true,
      helo_name: self.helo_name,
      stream: self.stream,
    }
  }

  /// Sets the domain name or address literal used in the `EHLO`/`LHLO` command.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_helo_name(mut self, helo_name: Either<&'static str, ShortBoxStrU8>) -> Self {
    self.helo_name = helo_name;
    self
  }
}

impl<SECRET, STREAM, STRING, TCX> SmtpClientBuilder<SECRET, STREAM, STRING, TCX>
where
  SECRET: Lease<SecretStr>,
  STREAM: Stream,
  STRING: Lease<str>,
  TCX: TlsCtx,
{
  /// Connects to the SMTP server specified in the inner parameters.
  #[inline]
  pub async fn connect(mut self) -> crate::Result<SmtpClient<STREAM, TCX>> {
    self.buffer.extend_from_copyable_slice(&[0; BUFFER_INCREMENT_LEN])?;
    let mut lines_range = LinesRange::new();
    if !Reply::parse(&mut self.buffer, &mut lines_range, &mut self.stream).await?.is_2xx() {
      return Err(SmtpError::UnexpectedResponseCode.into());
    }
    self.buffer.clear();
    let _ = self.buffer.extend_from_copyable_slices([
      "EHLO ".as_bytes(),
      self.helo_name.lease().as_bytes(),
      b"\r\n",
    ])?;
    self.stream.write_all(&self.buffer).await?;
    let (authentications, _capabilities) = {
      let reply = Reply::parse(&mut self.buffer, &mut lines_range, &mut self.stream).await?;
      let ehlo = Ehlo::parse(&reply)?;
      (ehlo.authentications, ehlo.capabilities)
    };
    self.authenticate(authentications, &mut lines_range).await?;
    Ok(SmtpClient::new(self.buffer, lines_range, self.stream))
  }

  async fn authenticate(
    &mut self,
    authentications: u64,
    lines_range: &mut LinesRange,
  ) -> crate::Result<()> {
    if !self.has_credentials {
      return Ok(());
    }
    let (available, username, secret) = match &self.credentials {
      Credentials::Plain { username, password } => {
        (&[Authentication::Login, Authentication::Plain], username, password)
      }
    };
    let Some(authentication) = available.iter().find(|elem| elem.has_bit(authentications)) else {
      return Err(SmtpError::AuthenticationError.into());
    };
    self.buffer.clear();
    #[expect(clippy::wildcard_enum_match_arm, reason = "too many variants")]
    match authentication {
      Authentication::Login => {
        let _ = self.buffer.extend_from_copyable_slices([
          b"AUTH ",
          authentication.strings().custom[0].as_bytes(),
          b"\r\n",
        ])?;
      }
      Authentication::Plain => {
        let secret_peek = secret.lease().peek()?;
        append_plain_auth(
          &mut self.buffer,
          authentication.strings().custom[0],
          secret_peek.as_bytes(),
          username.lease(),
        )?;
      }
      _ => {
        // All available authentications were covered so this branch is unreachable.
      }
    }
    self.stream.write_all(&self.buffer).await?;
    drop(SensitiveBytes::new(&mut self.buffer));
    for _ in 0..3 {
      let reply = Reply::parse(&mut self.buffer, lines_range, &mut self.stream).await?;
      match reply.code() {
        235 => return Ok(()),
        334 => {
          let encoded_challenge = reply.lines_str().into_iter().next().unwrap_or_default();
          let mut decoded_challenge_buffer = ArrayVectorCopy::<_, 32>::from_array([0; 32]);
          let decoded_challenge = base64_decode(
            Base64Alphabet::Standard,
            encoded_challenge.as_bytes(),
            &mut decoded_challenge_buffer,
          )?;
          let secret_peek;
          let bytes = match login_challenge(decoded_challenge) {
            Some(LoginChallenge::Password) => {
              secret_peek = secret.lease().peek()?;
              secret_peek.as_bytes()
            }
            Some(LoginChallenge::Username) => username.lease().as_bytes(),
            None => return Err(SmtpError::AuthenticationError.into()),
          };
          self.buffer.clear();
          let _ = encode_base64_into_buffer(Base64Alphabet::Standard, &mut self.buffer, bytes)?;
          self.buffer.extend_from_copyable_slice(b"\r\n")?;
          self.stream.write_all(&self.buffer).await?;
          drop(SensitiveBytes::new(&mut self.buffer));
        }
        _ => return Err(SmtpError::AuthenticationError.into()),
      }
    }
    Err(SmtpError::AuthenticationError.into())
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LoginChallenge {
  Password,
  Username,
}

fn append_plain_auth(
  buffer: &mut VectorUsize<u8>,
  mechanism: &str,
  secret: &[u8],
  username: &str,
) -> crate::Result<()> {
  let _ = buffer.extend_from_copyable_slices([b"AUTH ", mechanism.as_bytes(), b" "])?;
  let _ = encode_base64_many_into_buffer(
    Base64Alphabet::Standard,
    buffer,
    &["\0".as_bytes(), username.as_bytes(), b"\0", secret],
  )?;
  buffer.extend_from_copyable_slice(b"\r\n")?;
  Ok(())
}

fn login_challenge(mut challenge: &[u8]) -> Option<LoginChallenge> {
  challenge = challenge.strip_suffix(b":").unwrap_or(challenge).trim_ascii();
  if b"user name".eq_ignore_ascii_case(challenge) || b"username".eq_ignore_ascii_case(challenge) {
    Some(LoginChallenge::Username)
  } else if b"password".eq_ignore_ascii_case(challenge) {
    Some(LoginChallenge::Password)
  } else {
    None
  }
}
