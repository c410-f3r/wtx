mod authentication;
mod fetch;
mod simple_query;
mod stmt;

use crate::{
  collections::{SingleTypeStorage, TryExtend},
  database::{
    Database, DbClient, RecordValues, StmtCmd,
    client::{
      postgres::{
        Batch, Config, Postgres, PostgresError, PostgresRecords,
        client_buffer::ClientBuffer,
        message::MessageTy,
        misc::data_row,
        protocol::{encrypted_conn, initial_conn_msg},
      },
      rdbms::{clear_query_buffers, common_client_buffer::CommonClientBuffer},
    },
  },
  misc::{Lease, LeaseMut},
  net::{ConnectionState, Stream, StreamWriter as _, Uri},
  rng::CryptoRng,
  tls::{TlsConfig, TlsConnector, TlsCtx, TlsServerEndPoint, TlsStream},
};
use core::marker::PhantomData;

/// Executor
#[derive(Debug)]
pub struct PostgresClient<E, S, TCX> {
  pub(crate) cb: ClientBuffer,
  pub(crate) phantom: PhantomData<fn() -> E>,
  pub(crate) stream: TlsStream<S, TCX, true>,
}

impl<E, S, TCX> PostgresClient<E, S, TCX>
where
  E: From<crate::Error>,
  S: Stream,
  TCX: TlsCtx,
{
  /// Connects with an unencrypted stream.
  #[inline]
  pub async fn connect<RNG, STR, TCG, U>(
    mut client_buffer: ClientBuffer,
    config: &Config<'_>,
    mut tls_connector: TlsConnector<RNG, S, TCG, U>,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
    STR: Lease<str>,
    TCG: Lease<TlsConfig<TCX>> + SingleTypeStorage<Item = TCX>,
    U: Lease<Uri<STR>> + SingleTypeStorage<Item = STR>,
  {
    client_buffer.clear();
    let ClientBuffer { common, conn_params: _ } = &mut client_buffer;
    if TCX::TY.is_plain_text() {
      let mut output = tls_connector.connect().await?;
      return Self::do_connect(
        client_buffer,
        config,
        &mut output.rng,
        output.tls_stream,
        output.server_end_point,
      )
      .await;
    }
    {
      let mut sw = common.read_buffer.suffix_pusher();
      encrypted_conn(sw.inner_mut())?;
      tls_connector.stream_mut().write_all(sw.curr()).await?;
    }
    let mut buf = [0];
    let _read = tls_connector.stream_mut().read(buf.as_mut_slice().into()).await?;
    if buf != *b"S" {
      return Err(PostgresError::ServerDoesNotSupportEncryption.into());
    }
    *tls_connector.hash_leaf_cert_mut() = true;
    let mut output = tls_connector.connect().await?;
    return Self::do_connect(
      client_buffer,
      config,
      &mut output.rng,
      output.tls_stream,
      output.server_end_point,
    )
    .await;
  }

  /// See [`Batch`].
  ///
  /// Uses the default inline capacity. Use [`Self::batch_with`] if a different capacity is wanted.
  #[inline]
  pub fn batch(&mut self) -> Batch<'_, E, S, TCX> {
    self.batch_with()
  }

  /// See [`Batch`].
  ///
  /// `N` should be the number of issued commands within a batch operation. However, this is not a
  /// hard-rule. For example, if `N = 0` then the internal buffer will heap allocate instead of
  /// using the stack.
  #[inline]
  pub fn batch_with<const N: usize>(&mut self) -> Batch<'_, E, S, TCX, N> {
    Batch::<_, _, _, N>::new(self)
  }

  /// Mutable buffer reference
  #[inline]
  pub const fn cb_mut(&mut self) -> &mut ClientBuffer {
    &mut self.cb
  }

  async fn do_connect<RNG>(
    cb: ClientBuffer,
    config: &Config<'_>,
    rng: &mut RNG,
    stream: TlsStream<S, TCX, true>,
    tls_server_end_point: TlsServerEndPoint,
  ) -> crate::Result<Self>
  where
    RNG: CryptoRng,
  {
    let mut this = Self { cb, phantom: PhantomData, stream };
    this.send_initial_conn_msg(config).await?;
    this.manage_authentication(config, rng, tls_server_end_point).await?;
    this.read_after_authentication_data().await?;
    Ok(this)
  }

  async fn send_initial_conn_msg(&mut self, config: &Config<'_>) -> crate::Result<()> {
    let mut sw = self.cb.common.read_buffer.suffix_pusher();
    initial_conn_msg(config, sw.inner_mut())?;
    self.stream.write_all(sw.curr()).await?;
    Ok(())
  }
}

impl<E, S, TCX> DbClient for PostgresClient<E, S, TCX>
where
  E: From<crate::Error>,
  S: Stream,
  TCX: TlsCtx,
{
  type Database = Postgres<E>;

  #[inline]
  fn connection_state(&self) -> ConnectionState {
    self.stream.connection_state()
  }

  #[inline]
  async fn execute_many<'this, B>(
    &'this mut self,
    buffer: &mut B,
    cmd: &str,
    cb: impl FnMut(<Self::Database as Database>::Record<'_>) -> Result<(), E>,
  ) -> Result<(), E>
  where
    B: TryExtend<[<Self::Database as Database>::Records<'this>; 1]>,
  {
    _debug!("Executing `{cmd}`");
    let ClientBuffer { common, conn_params: _ } = &mut self.cb;
    let CommonClientBuffer { read_buffer, records_params, stmts, values_params } = common;
    clear_query_buffers(records_params, values_params);
    Self::simple_query_execute(
      buffer,
      cmd,
      read_buffer,
      records_params,
      stmts,
      &mut self.stream,
      values_params,
      cb,
    )
    .await
  }

  #[expect(clippy::wildcard_enum_match_arm, reason = "too many variants")]
  #[inline]
  async fn execute_stmt_many<SC, RV>(
    &mut self,
    sc: SC,
    rv: RV,
    mut cb: impl FnMut(<Self::Database as Database>::Record<'_>) -> Result<(), E>,
  ) -> Result<<Self::Database as Database>::Records<'_>, E>
  where
    RV: RecordValues<Self::Database>,
    SC: StmtCmd,
  {
    _debug!("Executing `{:?}`", sc.cmd());
    let Self { cb: client_buffer, phantom: _, stream } = self;
    let ClientBuffer { common, conn_params: _ } = client_buffer;
    let CommonClientBuffer { read_buffer, records_params, stmts, values_params } = common;
    clear_query_buffers(records_params, values_params);
    let tuple = Self::write_send_await_stmt_prepare(read_buffer, &rv, sc, stmts, stream).await?;
    let (_, stmt_cmd_id_array, stmt_mut) = tuple;
    Self::write_send_await_stmt_bind(read_buffer, rv, &stmt_cmd_id_array, stream).await?;
    let begin_data = read_buffer.current_end_idx().wrapping_add(7);
    let mut affected_rows = 0u64;
    *read_buffer.forbid_clear_mut() = true;
    loop {
      let msg = Self::fetch_msg(read_buffer, stream).await?;
      match msg.ty {
        MessageTy::CommandComplete(rows_len) => {
          affected_rows = u64::from(rows_len);
        }
        MessageTy::EmptyQueryResponse => {}
        MessageTy::DataRow(values_len) => {
          data_row(
            begin_data,
            read_buffer,
            records_params,
            stmt_mut.stmt(),
            values_len,
            values_params,
            0,
            &mut cb,
          )?;
        }
        MessageTy::ReadyForQuery => {
          break;
        }
        _ => {
          return Err(E::from(
            PostgresError::UnexpectedDatabaseMessage { received: msg.tag }.into(),
          ));
        }
      }
    }
    *read_buffer.forbid_clear_mut() = false;
    Ok(PostgresRecords::new(
      affected_rows,
      read_buffer.filled().get(begin_data..read_buffer.current_end_idx()).unwrap_or_default(),
      records_params,
      stmt_mut.into_stmt(),
      values_params,
    ))
  }

  #[inline]
  async fn ping(&mut self) -> Result<(), E> {
    self.execute_ignored("SELECT 1").await?;
    Ok(())
  }

  #[inline]
  async fn prepare(&mut self, cmd: &str) -> Result<u64, E> {
    let Self { cb, phantom: _, stream } = self;
    let ClientBuffer { common, conn_params: _ } = cb;
    let CommonClientBuffer { read_buffer, records_params, stmts, values_params } = common;
    clear_query_buffers(records_params, values_params);
    Ok(Self::write_send_await_stmt_prepare(read_buffer, &(), cmd, stmts, stream).await?.0)
  }
}

impl<E, S, TCX> Lease<PostgresClient<E, S, TCX>> for PostgresClient<E, S, TCX> {
  #[inline]
  fn lease(&self) -> &PostgresClient<E, S, TCX> {
    self
  }
}

impl<E, S, TCX> LeaseMut<PostgresClient<E, S, TCX>> for PostgresClient<E, S, TCX> {
  #[inline]
  fn lease_mut(&mut self) -> &mut PostgresClient<E, S, TCX> {
    self
  }
}
