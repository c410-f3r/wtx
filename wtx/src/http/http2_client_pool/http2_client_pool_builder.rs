use crate::{
  http::{
    HttpRecvParams,
    http2_client_pool::{Http2ClientPool, Http2RM},
    push_h2_alpn,
  },
  net::TcpParams,
  pool::{ResourceManager, SimplePool},
  rng::ChaCha20,
  sync::{AsyncMutex, AtomicCell},
  tls::TlsConfig,
};
use core::time::Duration;

const DEFAULT_IDLE_TIMEOUT_SECS: u64 = 60;

/// Allows the customization of parameters that control HTTP requests and responses.
#[derive(Debug)]
pub struct Http2ClientPoolBuilder<AUX, EX, TCX> {
  aux_fn: fn() -> crate::Result<AUX>,
  disable_auto_sni: bool,
  executor: EX,
  hrp: HttpRecvParams,
  idle_timeout: Option<Duration>,
  len: usize,
  rng: ChaCha20,
  tcp_params: TcpParams,
  tls_config: TlsConfig<TCX>,
}

impl<EX, TCX> Http2ClientPoolBuilder<(), EX, TCX> {
  /// Creates a new builder with the maximum number of connections delimited by `len`.
  ///
  /// The "h2" ALPN will always be pushed into the TLS configuration.
  #[inline]
  pub fn new(
    executor: EX,
    len: usize,
    rng: ChaCha20,
    mut tls_config: TlsConfig<TCX>,
  ) -> crate::Result<Self> {
    push_h2_alpn(&mut tls_config)?;
    Ok(Self {
      aux_fn: || Ok(()),
      disable_auto_sni: false,
      executor,
      hrp: HttpRecvParams::with_optioned_params(),
      idle_timeout: Some(Duration::from_secs(DEFAULT_IDLE_TIMEOUT_SECS)),
      len,
      rng,
      tcp_params: TcpParams::default(),
      tls_config,
    })
  }
}

#[cfg(feature = "tokio")]
impl<TCX> Http2ClientPoolBuilder<(), crate::executor::TokioExecutor, TCX> {
  /// Calls [`Self::new`] using the elements provided by the tokio project
  #[inline]
  pub fn tokio(len: usize, tls_config: TlsConfig<TCX>) -> crate::Result<Self> {
    use crate::rng::CryptoSeedableRng as _;
    Self::new(
      crate::executor::TokioExecutor::default(),
      len,
      ChaCha20::from_std_random()?,
      tls_config,
    )
  }
}

impl<AUX, EX, TCX> Http2ClientPoolBuilder<AUX, EX, TCX> {
  /// Function that returns auxiliary data.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_aux_fn<_AUX>(
    self,
    value: fn() -> crate::Result<_AUX>,
  ) -> Http2ClientPoolBuilder<_AUX, EX, TCX> {
    Http2ClientPoolBuilder {
      aux_fn: value,
      disable_auto_sni: self.disable_auto_sni,
      executor: self.executor,
      hrp: self.hrp,
      idle_timeout: self.idle_timeout,
      len: self.len,
      rng: self.rng,
      tcp_params: self.tcp_params,
      tls_config: self.tls_config,
    }
  }

  /// If `true`, then the SNI TLS extension won't be added with the hostname of the URL.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn set_disable_auto_sni(mut self, elem: bool) -> Self {
    self.disable_auto_sni = elem;
    self
  }

  /// See [`HttpRecvParams`].
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn set_http_conn_params(mut self, elem: HttpRecvParams) -> Self {
    self.hrp = elem;
    self
  }

  /// Connections that didn't receive any frame within this period are re-created before being
  /// handed out. Defaults to 60 seconds.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn set_idle_timeout(mut self, elem: Option<Duration>) -> Self {
    self.idle_timeout = elem;
    self
  }

  /// See [`ChaCha20`].
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn set_rng(mut self, elem: ChaCha20) -> Self {
    self.rng = elem;
    self
  }

  /// See [`TcpParams`].
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn set_tcp_params(mut self, elem: TcpParams) -> Self {
    self.tcp_params = elem;
    self
  }
}

impl<AUX, EX, TCX> Http2ClientPoolBuilder<AUX, EX, TCX>
where
  Http2RM<AUX, EX, TCX>: ResourceManager,
{
  /// Creates a new client with inner parameters.
  #[inline]
  pub fn build(self) -> Http2ClientPool<AUX, EX, TCX> {
    let hrp =
      if self.idle_timeout.is_some() { self.hrp.set_idle_detection(true) } else { self.hrp };
    Http2ClientPool {
      pool: SimplePool::new(
        self.len,
        Http2RM {
          aux_fn: self.aux_fn,
          disable_auto_sni: self.disable_auto_sni,
          executor: self.executor,
          hrp,
          idle_timeout: self.idle_timeout,
          rng: AtomicCell::new(self.rng),
          tcp_params: self.tcp_params,
          tls_config: AsyncMutex::new(self.tls_config),
        },
      ),
    }
  }
}
