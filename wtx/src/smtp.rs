//! Simple Mail Transfer Protocol

mod authentication;
mod capability;
mod credentials;
mod message;
mod message_builder;
mod protocol;
mod smtp_cc;
mod smtp_cc_wrappers;
mod smtp_client;
mod smtp_client_builder;
mod smtp_error;

pub use authentication::Authentication;
pub use capability::Capability;
pub use credentials::Credentials;
pub use message::Message;
pub use message_builder::MessageBuilder;
pub use smtp_client::SmtpClient;
pub use smtp_client_builder::SmtpClientBuilder;
pub use smtp_error::SmtpError;

const BUFFER_INCREMENT_LEN: usize = 128;

#[cfg(test)]
mod tests {
  use crate::{
    collections::VectorUsize,
    executor::StdRuntime,
    net::{StreamMock, StreamWriter as _},
    smtp::{
      BUFFER_INCREMENT_LEN,
      protocol::{LinesRange, reply::Reply},
    },
    tls::{KeySchedule, PlaintextCtx, TlsBuffer, TlsStream},
  };

  pub(crate) fn build_reply<'bytes, 'lr>(
    buffer: &'bytes mut VectorUsize<u8>,
    data: &[u8],
    lines_range: &'lr mut LinesRange,
  ) -> Reply<'bytes, 'lr> {
    buffer.clear();
    buffer.extend_from_copyable_slice(&[0; BUFFER_INCREMENT_LEN]).unwrap();
    lines_range.clear();
    StdRuntime::new().block_on(async {
      let mut stream = StreamMock::default();
      stream.write_all(data).await.unwrap();
      let mut tls_stream = TlsStream::<_, PlaintextCtx, true>::new(
        TlsBuffer::new(),
        KeySchedule::default(),
        0,
        0,
        stream,
      )
      .unwrap();
      Reply::parse(buffer, lines_range, &mut tls_stream).await.unwrap()
    })
  }
}
