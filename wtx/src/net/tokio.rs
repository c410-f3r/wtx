use crate::{
  collections::MaybeUninitSlice,
  net::{Stream, StreamCommon, StreamReader, StreamWriter},
};
use core::{
  num::NonZeroUsize,
  pin::Pin,
  task::{Context, Poll, ready},
};
use tokio::{
  io::{AsyncRead, AsyncWrite, AsyncWriteExt, ReadBuf, ReadHalf, WriteHalf},
  net::{
    TcpStream,
    tcp::{OwnedReadHalf, OwnedWriteHalf},
  },
};

impl Stream for TcpStream {
  type ChannelOwned = ();
  type ReadHalfOwned = OwnedReadHalf;
  type WriteHalfOwned = OwnedWriteHalf;

  #[inline]
  fn into_split(
    self,
  ) -> crate::Result<(Self::ChannelOwned, Self::ReadHalfOwned, Self::WriteHalfOwned)> {
    let (read, write) = self.into_split();
    Ok(((), read, write))
  }
}

impl StreamCommon for OwnedReadHalf {}

impl StreamCommon for OwnedWriteHalf {}

impl<T> StreamCommon for ReadHalf<T> where T: AsyncRead {}

impl StreamCommon for TcpStream {}

impl<T> StreamCommon for WriteHalf<T> where T: AsyncWrite {}

impl StreamReader for OwnedReadHalf {
  #[inline]
  async fn read(&mut self, bytes: MaybeUninitSlice<'_, u8>) -> crate::Result<Option<NonZeroUsize>> {
    ReadFut::new(bytes.into_tokio_read_buf(), self).await
  }
}

impl<T> StreamReader for ReadHalf<T>
where
  T: AsyncRead,
{
  #[inline]
  async fn read(&mut self, bytes: MaybeUninitSlice<'_, u8>) -> crate::Result<Option<NonZeroUsize>> {
    ReadFut::new(bytes.into_tokio_read_buf(), self).await
  }
}

impl StreamReader for TcpStream {
  #[inline]
  async fn read(&mut self, bytes: MaybeUninitSlice<'_, u8>) -> crate::Result<Option<NonZeroUsize>> {
    ReadFut::new(bytes.into_tokio_read_buf(), self).await
  }
}

impl StreamWriter for OwnedWriteHalf {
  #[inline]
  async fn write_all(&mut self, bytes: &[u8]) -> crate::Result<()> {
    <Self as AsyncWriteExt>::write_all(self, bytes).await?;
    Ok(())
  }

  #[inline]
  async fn write_all_vectored(&mut self, bytes: &[&[u8]]) -> crate::Result<()> {
    _local_write_all_vectored!(bytes, self, |io_slices| self.write_vectored(io_slices).await);
    Ok(())
  }
}

impl StreamWriter for TcpStream {
  #[inline]
  async fn write_all(&mut self, bytes: &[u8]) -> crate::Result<()> {
    <Self as AsyncWriteExt>::write_all(self, bytes).await?;
    Ok(())
  }

  #[inline]
  async fn write_all_vectored(&mut self, bytes: &[&[u8]]) -> crate::Result<()> {
    _local_write_all_vectored!(bytes, self, |io_slices| self.write_vectored(io_slices).await);
    Ok(())
  }
}

impl<T> StreamWriter for WriteHalf<T>
where
  T: AsyncWrite,
{
  #[inline]
  async fn write_all(&mut self, bytes: &[u8]) -> crate::Result<()> {
    <Self as AsyncWriteExt>::write_all(self, bytes).await?;
    Ok(())
  }

  #[inline]
  async fn write_all_vectored(&mut self, bytes: &[&[u8]]) -> crate::Result<()> {
    _local_write_all_vectored!(bytes, self, |io_slices| self.write_vectored(io_slices).await);
    Ok(())
  }
}

struct ReadFut<'any, R: ?Sized> {
  read_buf: ReadBuf<'any>,
  reader: &'any mut R,
}

impl<'any, R: ?Sized> ReadFut<'any, R> {
  #[inline]
  const fn new(read_buf: ReadBuf<'any>, reader: &'any mut R) -> Self {
    Self { read_buf, reader }
  }
}

impl<R> Future for ReadFut<'_, R>
where
  R: AsyncRead + Unpin + ?Sized,
{
  type Output = crate::Result<Option<NonZeroUsize>>;

  fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
    let Self { read_buf, reader } = &mut *self;
    ready!(Pin::new(reader).poll_read(cx, read_buf))?;
    Poll::Ready(Ok(NonZeroUsize::new(read_buf.filled().len())))
  }
}

#[cfg(unix)]
mod unix {
  use crate::{
    collections::MaybeUninitSlice,
    net::{Stream, StreamCommon, StreamReader, StreamWriter, tokio::ReadFut},
  };
  use core::num::NonZeroUsize;
  use tokio::{
    io::AsyncWriteExt,
    net::{
      UnixStream,
      unix::{OwnedReadHalf, OwnedWriteHalf},
    },
  };

  impl StreamCommon for OwnedReadHalf {}
  impl StreamReader for OwnedReadHalf {
    #[inline]
    async fn read(
      &mut self,
      bytes: MaybeUninitSlice<'_, u8>,
    ) -> crate::Result<Option<NonZeroUsize>> {
      ReadFut::new(bytes.into_tokio_read_buf(), self).await
    }
  }
  impl StreamWriter for OwnedWriteHalf {
    #[inline]
    async fn write_all(&mut self, bytes: &[u8]) -> crate::Result<()> {
      <Self as AsyncWriteExt>::write_all(self, bytes).await?;
      Ok(())
    }

    #[inline]
    async fn write_all_vectored(&mut self, bytes: &[&[u8]]) -> crate::Result<()> {
      _local_write_all_vectored!(bytes, self, |io_slices| self.write_vectored(io_slices).await);
      Ok(())
    }
  }

  impl StreamCommon for OwnedWriteHalf {}

  impl Stream for UnixStream {
    type ChannelOwned = ();
    type ReadHalfOwned = OwnedReadHalf;
    type WriteHalfOwned = OwnedWriteHalf;

    #[inline]
    fn into_split(
      self,
    ) -> crate::Result<(Self::ChannelOwned, Self::ReadHalfOwned, Self::WriteHalfOwned)> {
      let (read, write) = self.into_split();
      Ok(((), read, write))
    }
  }
  impl StreamCommon for UnixStream {}
  impl StreamReader for UnixStream {
    #[inline]
    async fn read(
      &mut self,
      bytes: MaybeUninitSlice<'_, u8>,
    ) -> crate::Result<Option<NonZeroUsize>> {
      ReadFut::new(bytes.into_tokio_read_buf(), self).await
    }
  }
  impl StreamWriter for UnixStream {
    #[inline]
    async fn write_all(&mut self, bytes: &[u8]) -> crate::Result<()> {
      <Self as AsyncWriteExt>::write_all(self, bytes).await?;
      Ok(())
    }

    #[inline]
    async fn write_all_vectored(&mut self, bytes: &[&[u8]]) -> crate::Result<()> {
      _local_write_all_vectored!(bytes, self, |io_slices| self.write_vectored(io_slices).await);
      Ok(())
    }
  }
}
