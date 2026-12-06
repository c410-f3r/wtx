use core::num::NonZeroUsize;
use wtx::{
  collections::MaybeUninitSlice,
  net::{Stream, StreamReader, StreamWriter},
  sync::{Arc, AsyncMutex},
  tls::{TlsCtx, TlsStream, TlsStreamReader, TlsStreamWriter},
};

pub trait AfterHandshakeStream {
  async fn export_keying_material(
    &mut self,
    context: Option<&[u8]>,
    label: &[u8],
    output: &mut [u8],
  ) -> wtx::Result<()>;

  async fn read(&mut self, bytes: MaybeUninitSlice<'_, u8>) -> wtx::Result<Option<NonZeroUsize>>;

  async fn refresh_traffic_keys(&mut self) -> wtx::Result<()>;

  async fn send_close_notify(&mut self) -> wtx::Result<()>;

  async fn write_all(&mut self, bytes: &[u8]) -> wtx::Result<()>;
}

impl<S, TCX, const IS_CLIENT: bool> AfterHandshakeStream for TlsStream<S, TCX, IS_CLIENT>
where
  S: Stream,
  TCX: TlsCtx,
{
  async fn export_keying_material(
    &mut self,
    context: Option<&[u8]>,
    label: &[u8],
    output: &mut [u8],
  ) -> wtx::Result<()> {
    TlsStream::export_keying_material(self, context, label, output)
  }

  async fn read(&mut self, bytes: MaybeUninitSlice<'_, u8>) -> wtx::Result<Option<NonZeroUsize>> {
    <Self as StreamReader>::read(self, bytes).await
  }

  async fn refresh_traffic_keys(&mut self) -> wtx::Result<()> {
    TlsStream::refresh_traffic_keys(self).await
  }

  async fn send_close_notify(&mut self) -> wtx::Result<()> {
    TlsStream::send_close_notify(self).await
  }

  async fn write_all(&mut self, bytes: &[u8]) -> wtx::Result<()> {
    <Self as StreamWriter>::write_all(self, bytes).await
  }
}

pub struct SplitAfterHandshake<'any, SR, SW, TCX, const IS_CLIENT: bool> {
  pub reader: &'any mut TlsStreamReader<SR, TCX, IS_CLIENT>,
  pub writer: &'any Arc<AsyncMutex<TlsStreamWriter<SW, TCX, IS_CLIENT>>>,
}

impl<SR, SW, TCX, const IS_CLIENT: bool> AfterHandshakeStream
  for SplitAfterHandshake<'_, SR, SW, TCX, IS_CLIENT>
where
  SR: StreamReader,
  SW: StreamWriter,
  TCX: TlsCtx,
{
  async fn export_keying_material(
    &mut self,
    context: Option<&[u8]>,
    label: &[u8],
    output: &mut [u8],
  ) -> wtx::Result<()> {
    self.writer.lock().await.export_keying_material(context, label, output)
  }

  async fn read(&mut self, bytes: MaybeUninitSlice<'_, u8>) -> wtx::Result<Option<NonZeroUsize>> {
    TlsStreamReader::<SR, TCX, IS_CLIENT>::read(self.reader, bytes).await
  }

  async fn refresh_traffic_keys(&mut self) -> wtx::Result<()> {
    let mut writer = self.writer.lock().await;
    writer.refresh_traffic_keys().await
  }

  async fn send_close_notify(&mut self) -> wtx::Result<()> {
    let mut writer = self.writer.lock().await;
    writer.send_close_notify().await
  }

  async fn write_all(&mut self, bytes: &[u8]) -> wtx::Result<()> {
    let mut writer = self.writer.lock().await;
    TlsStreamWriter::<SW, TCX, IS_CLIENT>::write_all(&mut writer, bytes).await
  }
}
