//! SMTP client sending an email over a secure connection (Implicit TLS).

extern crate tokio;
extern crate wtx;

use wtx::{
  net::Uri,
  secret::SecretStr,
  smtp::{Credentials, MessageBuilder, SmtpClientBuilder},
  tls::{TlsConfig, TlsConnectorBuilder},
};

#[tokio::main]
async fn main() -> wtx::Result<()> {
  let tls_stream = TlsConnectorBuilder::tokio(Uri::new("smtps://smtp.dolan.com"))
    .build(TlsConfig::from_ccadb()?)
    .await?
    .connect()
    .await?
    .tls_stream;
  let message = MessageBuilder::new()
    .set_from("ugandan@knuckles.com")?
    .set_subject("The wey")?
    .set_text_body("Do you know de wey?")?
    .set_to(&["pepe@thefrog.com"])?
    .build()?;
  SmtpClientBuilder::from_stream(tls_stream)?
    .set_credentials(Credentials::Plain {
      username: "OhNo",
      password: SecretStr::from_mut(&mut String::from("Cr1ng3"))?,
    })
    .connect()
    .await?
    .send(message)
    .await?;
  Ok(())
}
