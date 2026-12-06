//! WebSocket client that reads and writes frames in different tasks.
//!
//! Special frames aren't automatically handled by the system in concurrent scenarios because there are
//! multiple ways to synchronize resources. In this example, special frames are managed using a
//! mutex but you can utilize any other method.
//!
//! `wtx-client-concurrent` is an example that uses a channel.

extern crate tokio;
extern crate wtx;
extern crate wtx_examples;

use wtx::{
  collections::VectorUsize,
  net::Uri,
  rng::{ChaCha20, CryptoSeedableRng as _},
  sync::{Arc, AsyncMutex},
  tls::{TlsConfig, TlsConnectorBuilder},
  web_socket::{Frame, OpCode, WebSocketConnector, WebSocketPayloadOrigin},
};
use wtx_examples::{ROOT_CA, uri_from_args};

#[tokio::main]
async fn main() -> wtx::Result<()> {
  let uri = Uri::new(uri_from_args());
  let tls_connector = TlsConnectorBuilder::tokio(uri)
    .build(TlsConfig::from_trust_anchors_pem([ROOT_CA])?, ChaCha20::from_std_random()?)
    .await?;
  let ws = WebSocketConnector::default().connect(tls_connector).await?;
  let (stream_channel, mut stream_reader, stream_writer) = ws.into_split()?;
  let stream_writer_channel = Arc::new(AsyncMutex::new(stream_writer));
  let stream_writer_writer = stream_writer_channel.clone();

  let channel_fut = async {
    loop {
      let data = stream_channel.listen().await;
      if stream_writer_channel.lock().await.manage_channel_data(data).await? {
        break;
      }
    }
    wtx::Result::Ok(())
  };

  let reader_fut = async {
    let mut buffer = VectorUsize::new();
    loop {
      let frame = stream_reader.read_frame(&mut buffer, WebSocketPayloadOrigin::Adaptive).await?;
      match (frame.op_code(), frame.text_payload()) {
        // A special version of this frame has already been sent to the channel
        (OpCode::Close, _) => break,
        // A `Pong` frame with the same content has already been sent to the channel
        (OpCode::Ping, _) => {}
        (_, text) => {
          if let Some(elem) = text {
            println!("Received text frame: {elem}")
          }
        }
      }
    }
    wtx::Result::Ok(())
  };

  let writer_fut = async {
    stream_writer_writer.lock().await.write_frame(Frame::new_fin(OpCode::Close, *b"Bye")?).await?;
    wtx::Result::Ok(())
  };

  let (channel_rslt, reader_rslt, writer_rslt) = tokio::join!(channel_fut, reader_fut, writer_fut);
  channel_rslt?;
  reader_rslt?;
  writer_rslt?;
  Ok(())
}
