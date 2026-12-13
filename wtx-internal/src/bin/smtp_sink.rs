//! smtp-sink

use core::time::Duration;
use std::{
  env,
  mem::DropGuard,
  path::Path,
  process::{Command, Stdio},
};
use tokio::fs;
use wtx::{
  net::Uri,
  smtp::{MessageBuilder, SmtpClientBuilder},
  tls::{TlsConfig, TlsConnectorBuilder},
};

#[tokio::main]
async fn main() {
  let Some(executable) = env::var_os("SMTP_SINK") else {
    panic!();
  };
  let dir = env::temp_dir().join("wtx-smtp-sink");
  let _ = fs::remove_dir_all(&dir).await;
  fs::create_dir_all(&dir).await.unwrap();
  let dump_template = dir.join("message.");
  let child = Command::new(executable)
    .arg("-a")
    .arg("-d")
    .arg(&dump_template)
    .arg("127.0.0.1:9100")
    .arg("1")
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .unwrap();
  let _guard = DropGuard::new(child, |mut el| {
    let _ = el.kill();
    let _ = el.wait();
  });
  tokio::time::sleep(Duration::from_secs(2)).await;
  SmtpClientBuilder::from_stream(
    TlsConnectorBuilder::tokio(Uri::new("127.0.0.1:9100"))
      .build(TlsConfig::plaintext())
      .await
      .unwrap()
      .connect()
      .await
      .unwrap()
      .tls_stream,
  )
  .unwrap()
  .connect()
  .await
  .unwrap()
  .send(
    MessageBuilder::new()
      .set_from("from@example.com")
      .unwrap()
      .set_to(&["one@example.com", "two@example.com"])
      .unwrap()
      .set_subject("wtx")
      .unwrap()
      .set_text_body("Hello from smtp-sink")
      .unwrap()
      .build()
      .unwrap(),
  )
  .await
  .unwrap();
  tokio::time::sleep(Duration::from_secs(2)).await;
  let dump = read_dump(&dir).await;
  assert!(dump.contains("From: from@example.com"));
  assert!(dump.contains("Subject: wtx"));
  assert!(dump.contains("To: one@example.com, two@example.com"));
  assert!(dump.contains("X-Mail-Args: <from@example.com>"));
  assert!(dump.contains("X-Rcpt-Args: <one@example.com>"));
  assert!(dump.contains("X-Rcpt-Args: <two@example.com>"));
}

async fn read_dump(dir: &Path) -> String {
  for _ in 0..5 {
    let mut read_dir = fs::read_dir(dir).await.unwrap();
    while let Some(entry) = read_dir.next_entry().await.unwrap() {
      let path = entry.path();
      if entry.file_type().await.unwrap().is_file()
        && let Ok(content) = fs::read_to_string(&path).await
        && content.contains("Hello from smtp-sink")
      {
        return content;
      }
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
  }
  panic!("Couldn't read smtp-sink response");
}
