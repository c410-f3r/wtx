/// Manager of a specific pool resource.
pub trait ResourceManager {
  /// Auxiliary data used by the [`Self::create`] method.
  type CreateAux: ?Sized;
  /// Any custom error.
  type Error: From<crate::Error>;
  /// Auxiliary data used by the [`Self::recycle`] method.
  type RecycleAux: ?Sized;
  /// Any pool resource.
  type Resource;

  /// Creates a new resource instance based on the contents of this manager.
  fn create(
    &self,
    aux: &Self::CreateAux,
  ) -> impl Future<Output = Result<Self::Resource, Self::Error>>;

  /// If a resource is in an invalid state.
  fn is_invalid(&self, resource: &Self::Resource) -> bool;

  /// Re-creates a new valid instance. Should be called if `resource` is invalid.
  fn recycle(
    &self,
    aux: &Self::RecycleAux,
    resource: &mut Self::Resource,
  ) -> impl Future<Output = Result<(), Self::Error>>;
}

impl ResourceManager for () {
  type CreateAux = ();
  type Error = crate::Error;
  type RecycleAux = ();
  type Resource = ();

  #[inline]
  async fn create(&self, _: &Self::CreateAux) -> Result<Self::Resource, Self::Error> {
    Ok(())
  }

  #[inline]
  fn is_invalid(&self, _: &Self::Resource) -> bool {
    false
  }

  #[inline]
  async fn recycle(&self, _: &Self::RecycleAux, _: &mut Self::Resource) -> Result<(), Self::Error> {
    Ok(())
  }
}

/// Manages generic resources that are always valid and don't require logic for recycling.
#[derive(Debug)]
pub struct SimpleRM<F> {
  /// Create callback
  pub cb: F,
}

impl<F> SimpleRM<F> {
  /// Shortcut constructor
  #[inline]
  pub const fn new(cb: F) -> Self {
    Self { cb }
  }
}

impl<ER, F, R> ResourceManager for SimpleRM<F>
where
  ER: From<crate::Error>,
  F: Fn() -> Result<R, ER>,
{
  type CreateAux = ();
  type Error = ER;
  type RecycleAux = ();
  type Resource = R;

  #[inline]
  async fn create(&self, _: &Self::CreateAux) -> Result<Self::Resource, Self::Error> {
    (self.cb)()
  }

  #[inline]
  fn is_invalid(&self, _: &Self::Resource) -> bool {
    false
  }

  #[inline]
  async fn recycle(&self, _: &Self::RecycleAux, _: &mut Self::Resource) -> Result<(), Self::Error> {
    Ok(())
  }
}

#[cfg(feature = "postgres-pool")]
pub(crate) mod database {
  macro_rules! _executor {
    ($uri_secret:expr, |$config:ident, $uri:ident| $cb:expr) => {{
      let peek = $uri_secret.peek()?;
      let $uri = crate::net::UriRef::new(&*peek);
      let config_rslt = crate::database::client::postgres::Config::from_uri(&$uri);
      let $config = config_rslt?;
      <_>::from($cb.await?)
    }};
  }

  use crate::{
    database::{
      DEFAULT_MAX_STMTS, DbClient as _,
      client::postgres::{ClientBuffer, PostgresClient},
    },
    executor::Executor,
    misc::{Lease, LeaseMut},
    net::TcpParams,
    pool::ResourceManager,
    rng::ChaCha20,
    secret::SecretStr,
    sync::{Arc, AtomicCell},
    tls::{TlsConfig, TlsConnectorBuilder, TlsCtx},
  };
  use core::{marker::PhantomData, mem};

  /// A [`PostgresRM`] instance with
  pub type PostgresRMDefault<ER, EX, TCX> =
    PostgresRM<ER, EX, PostgresClient<ER, <EX as Executor>::TcpStream, TCX>, TCX>;

  /// Manages generic database executors.
  #[derive(Debug)]
  pub struct PostgresRM<ER, EX, R, TCX> {
    _executor: EX,
    max_stmts: usize,
    phantom: PhantomData<(fn() -> ER, R)>,
    rng: AtomicCell<ChaCha20>,
    tcp_params: TcpParams,
    tls_config: Arc<TlsConfig<TCX>>,
    uri: SecretStr,
  }

  #[cfg(feature = "tokio")]
  impl<ER, R, TCX> PostgresRM<ER, crate::executor::TokioExecutor, R, TCX> {
    /// [`Self::new`] with the elements provided by the tokio project.
    #[inline]
    pub fn tokio(rng: ChaCha20, tls_config: TlsConfig<TCX>, uri: SecretStr) -> crate::Result<Self> {
      Self::new(crate::executor::TokioExecutor::default(), rng, tls_config, uri)
    }
  }

  impl<ER, EX, R, TCX> PostgresRM<ER, EX, R, TCX> {
    /// Generic resource manager
    #[inline]
    pub fn new(
      executor: EX,
      rng: ChaCha20,
      tls_config: TlsConfig<TCX>,
      uri: SecretStr,
    ) -> crate::Result<Self> {
      Ok(Self {
        _executor: executor,
        max_stmts: DEFAULT_MAX_STMTS,
        phantom: PhantomData,
        rng: AtomicCell::new(rng),
        tcp_params: TcpParams::default(),
        tls_config: tls_config.into(),
        uri,
      })
    }
  }

  impl<ER, EX, R, TCX> Lease<PostgresRM<ER, EX, R, TCX>> for PostgresRM<ER, EX, R, TCX> {
    #[inline]
    fn lease(&self) -> &PostgresRM<ER, EX, R, TCX> {
      self
    }
  }

  impl<ER, EX, R, TCX> LeaseMut<PostgresRM<ER, EX, R, TCX>> for PostgresRM<ER, EX, R, TCX> {
    #[inline]
    fn lease_mut(&mut self) -> &mut PostgresRM<ER, EX, R, TCX> {
      self
    }
  }

  impl<ER, EX, R, TCX> ResourceManager for PostgresRM<ER, EX, R, TCX>
  where
    ER: From<crate::Error>,
    EX: Executor,
    R: From<PostgresClient<ER, EX::TcpStream, TCX>>
      + LeaseMut<PostgresClient<ER, EX::TcpStream, TCX>>,
    TCX: TlsCtx,
  {
    type CreateAux = ();
    type Error = ER;
    type RecycleAux = ();
    type Resource = R;

    #[inline]
    async fn create(&self, _: &Self::CreateAux) -> Result<Self::Resource, Self::Error> {
      let client_buffer = ClientBuffer::new(self.max_stmts, &mut &self.rng);
      let rng = &mut &self.rng;
      let tls_config = &*self.tls_config;
      Ok(_executor!(&self.uri, |postgres_config, uri| {
        let tls_connector = TlsConnectorBuilder::new(EX::default(), uri)
          .set_tcp_params(self.tcp_params)
          .build_with_rng(tls_config, rng)
          .await?;
        PostgresClient::connect(client_buffer, &postgres_config, tls_connector)
      }))
    }

    #[inline]
    fn is_invalid(&self, resource: &Self::Resource) -> bool {
      !resource.lease().connection_state().is_open()
    }

    #[inline]
    async fn recycle(
      &self,
      _: &Self::RecycleAux,
      resource: &mut Self::Resource,
    ) -> Result<(), Self::Error> {
      let mut client_buffer = ClientBuffer::new(self.max_stmts, &mut &self.rng);
      let rng = &mut &self.rng;
      let tls_config = &*self.tls_config;
      mem::swap(&mut client_buffer, &mut resource.lease_mut().cb);
      *resource = _executor!(&self.uri, |postgres_config, uri| {
        let tls_connector = TlsConnectorBuilder::new(EX::default(), uri)
          .set_tcp_params(self.tcp_params)
          .build_with_rng(tls_config, rng)
          .await?;
        PostgresClient::connect(client_buffer, &postgres_config, tls_connector)
      });
      Ok(())
    }
  }
}
