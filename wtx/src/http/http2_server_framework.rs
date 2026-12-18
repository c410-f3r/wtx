//! Tools and libraries that make it easier to write, maintain, and scale web applications.

#![expect(clippy::infinite_loop, reason = "expected behavior of a server")]

#[macro_use]
mod macros;

mod cors_middleware;
mod dyn_params;
mod endpoint;
mod endpoint_node;
#[cfg(feature = "http-session")]
mod endpoints;
mod form_data;
mod http2_server_framework_error;
mod http_router;
mod http_router_chain;
mod http_router_node;
mod json_reply;
mod methods;
mod middleware;
mod misc;
mod path;
mod path_params;
mod redirect;
mod res_finalizer;
mod state;
#[cfg(test)]
mod tests;
mod verbatim_params;

use crate::{
  collections::ArrayVectorCopy,
  executor::{Executor, Runtime as _},
  http::{
    AutoStream, HttpRecvParams, ManualStream, MsgBufferString, OperationMode, Request, Response,
    StatusCode, push_h2_alpn,
  },
  http2::{Http2, Http2Buffer, Http2ErrorCode, Http2RecvStatus, ServerStream},
  net::{Stream, StreamReader, StreamWriter, TcpListener as _, TcpParams, TcpStream as _, Uri},
  rng::{CryptoRng, CryptoSeedableRng, SeedableRng as _, Xorshift64},
  sync::Arc,
  tls::{TlsAcceptor, TlsConfig, TlsCtx, TlsCtxSk},
};
use core::{mem, net::IpAddr, num::NonZeroUsize};
pub use cors_middleware::{CorsMiddleware, OriginResponse};
pub use dyn_params::DynParams;
pub use endpoint::Endpoint;
pub use endpoint_node::EndpointNode;
#[cfg(feature = "http-session")]
pub use endpoints::log_out;
pub use form_data::*;
pub use http_router::HttpRouter;
pub use http_router_chain::HttpRouterChain;
pub use http_router_node::HttpRouterNode;
pub use http2_server_framework_error::Http2ServerFrameworkError;
pub use json_reply::*;
pub use methods::{
  delete::{Delete, delete},
  get::{Get, get},
  json::{Json, json},
  patch::{Patch, patch},
  post::{Post, post},
  put::{Put, put},
  web_socket::{WebSocket, web_socket},
};
pub use middleware::Middleware;
pub use path::Path;
pub use path_params::PathParams;
pub use redirect::Redirect;
pub use res_finalizer::ResFinalizer;
pub use state::{State, StateClean, StateGeneric, StateTest};
pub use verbatim_params::VerbatimParams;

type LocalStream<EX, TCX> =
  ServerStream<<<EX as Executor>::TcpStream as Stream>::WriteHalfOwned, TCX>;
type WriteHalf<EX> = <<EX as Executor>::TcpStream as Stream>::WriteHalfOwned;

/// Routing decision taken while the stream's request head is still available.
enum StreamRoute {
  /// The request should be fully received before being handled.
  Auto { steps: ArrayVectorCopy<HttpRouterNode, 4> },
  /// The user takes control of the stream immediately after the request head.
  Manual { req: Request<MsgBufferString>, steps: ArrayVectorCopy<HttpRouterNode, 4> },
  /// The path exists but no endpoint is registered for the request method.
  Unmatched { steps: ArrayVectorCopy<HttpRouterNode, 4> },
}

/// HTTP/2 Server Framework
#[derive(Debug)]
pub struct Http2ServerFramework<DA, EC, EN, ER, EX, M, RC, RNG, TCX>
where
  EX: Executor,
{
  data: DA,
  error_cb: EC,
  executor: EX,
  http_router: HttpRouter<DA, EN, ER, M, LocalStream<EX, TCX>>,
  hrc: HttpRecvParams,
  local_runtime_cb: RC,
  local_runtimes: Option<NonZeroUsize>,
  rng: RNG,
  tcp_params: TcpParams,
  tls_config: Arc<TlsConfig<TCX>>,
}

impl<ERR, EX, RNG, TCX>
  Http2ServerFramework<
    (),
    fn(ERR),
    (),
    ERR,
    EX,
    (),
    fn() -> Result<<EX as Executor>::LocalRuntime, ERR>,
    RNG,
    TCX,
  >
where
  ERR: From<crate::Error>,
  EX: Executor,
{
  /// Taking aside the provided parameters, everything else is set to default values.
  ///
  /// The "h2" ALPN will always be pushed into the TLS configuration.
  ///
  /// The framework starts with an empty router. Call [`Self::set_http_router`] before running.
  #[inline]
  pub fn new(executor: EX, rng: RNG, mut tls_config: TlsConfig<TCX>) -> crate::Result<Self> {
    push_h2_alpn(&mut tls_config)?;
    let error_cb: fn(_) = |_| {};
    let local_runtime_cb: fn() -> _ = || Ok(EX::LocalRuntime::new()?);
    Ok(Self {
      data: (),
      error_cb,
      executor,
      http_router: HttpRouter::empty(),
      hrc: HttpRecvParams::with_optioned_params(),
      local_runtime_cb,
      local_runtimes: None,
      rng,
      tcp_params: TcpParams::default(),
      tls_config: tls_config.into(),
    })
  }
}

#[cfg(feature = "tokio")]
impl<ERR, TCX>
  Http2ServerFramework<
    (),
    fn(ERR),
    (),
    ERR,
    crate::executor::TokioExecutor,
    (),
    fn() -> Result<<crate::executor::TokioExecutor as Executor>::LocalRuntime, ERR>,
    crate::rng::ChaCha20,
    TCX,
  >
where
  ERR: From<crate::Error>,
{
  /// Calls [`Self::new`] using the elements provided by the tokio project
  #[inline]
  pub fn tokio(tls_config: TlsConfig<TCX>) -> crate::Result<Self> {
    Self::new(
      crate::executor::TokioExecutor::default(),
      crate::rng::ChaCha20::from_std_random()?,
      tls_config,
    )
  }
}

impl<DA, EC, ER, EX, RC, RNG, TCX> Http2ServerFramework<DA, EC, (), ER, EX, (), RC, RNG, TCX>
where
  EX: Executor,
{
  /// Shared data that is cloned across connections and streams.
  ///
  /// Must be called before [`Self::set_http_router`] because changing the data type also requires
  /// rebuilding the empty router.
  #[inline]
  pub fn set_data<_DA>(
    self,
    value: _DA,
  ) -> Http2ServerFramework<_DA, EC, (), ER, EX, (), RC, RNG, TCX> {
    Http2ServerFramework {
      data: value,
      error_cb: self.error_cb,
      executor: self.executor,
      http_router: HttpRouter::<_DA, (), ER, (), LocalStream<EX, TCX>>::empty(),
      hrc: self.hrc,
      local_runtime_cb: self.local_runtime_cb,
      local_runtimes: self.local_runtimes,
      rng: self.rng,
      tcp_params: self.tcp_params,
      tls_config: self.tls_config,
    }
  }
}

impl<DA, EC, EN, ER, EX, M, RC, RNG, TCX> Http2ServerFramework<DA, EC, EN, ER, EX, M, RC, RNG, TCX>
where
  EX: Executor,
{
  /// Sets the error callback function.
  #[inline]
  pub fn set_error_cb<_EC>(
    self,
    value: _EC,
  ) -> Http2ServerFramework<DA, _EC, EN, ER, EX, M, RC, RNG, TCX> {
    Http2ServerFramework {
      data: self.data,
      error_cb: value,
      executor: self.executor,
      http_router: self.http_router,
      hrc: self.hrc,
      local_runtime_cb: self.local_runtime_cb,
      local_runtimes: self.local_runtimes,
      rng: self.rng,
      tcp_params: self.tcp_params,
      tls_config: self.tls_config,
    }
  }

  /// Mutable Random Number Generator.
  #[inline]
  pub const fn rng_mut(&mut self) -> &mut RNG {
    &mut self.rng
  }

  /// See [`HttpRecvParams`].
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn set_http_recv_params(mut self, value: HttpRecvParams) -> Self {
    self.hrc = value;
    self
  }

  /// Sets the router used to dispatch requests.
  ///
  /// [`Self::new`] starts with an empty router, so this must be called before any `run` method.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub fn set_http_router<_EN, _M>(
    self,
    value: HttpRouter<DA, _EN, ER, _M, LocalStream<EX, TCX>>,
  ) -> Http2ServerFramework<DA, EC, _EN, ER, EX, _M, RC, RNG, TCX> {
    Http2ServerFramework {
      data: self.data,
      error_cb: self.error_cb,
      executor: self.executor,
      http_router: value,
      hrc: self.hrc,
      local_runtime_cb: self.local_runtime_cb,
      local_runtimes: self.local_runtimes,
      rng: self.rng,
      tcp_params: self.tcp_params,
      tls_config: self.tls_config,
    }
  }

  /// Allows the tweaking of the chosen runtime.
  #[inline]
  pub fn set_local_runtime_cb<_RC>(
    self,
    value: _RC,
  ) -> Http2ServerFramework<DA, EC, EN, ER, EX, M, _RC, RNG, TCX> {
    Http2ServerFramework {
      data: self.data,
      error_cb: self.error_cb,
      executor: self.executor,
      http_router: self.http_router,
      hrc: self.hrc,
      local_runtime_cb: value,
      local_runtimes: self.local_runtimes,
      rng: self.rng,
      tcp_params: self.tcp_params,
      tls_config: self.tls_config,
    }
  }

  /// The number of spawned runtimes. Shouldn't be greater than the number of available threads.
  ///
  /// Only works when calling [`Self::run_in_threads`]. If [`None`], defaults to the number of threads.
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn set_local_runtimes(mut self, value: Option<NonZeroUsize>) -> Self {
    self.local_runtimes = value;
    self
  }

  /// See [`TcpParams`].
  #[inline]
  #[must_use = must_use_itself_generic_doc!()]
  pub const fn set_tcp_params(mut self, value: TcpParams) -> Self {
    self.tcp_params = value;
    self
  }
}

impl<DA, EC, EN, ER, EX, M, RC, RNG, TCX> Http2ServerFramework<DA, EC, EN, ER, EX, M, RC, RNG, TCX>
where
  EC: Clone + Fn(ER) + 'static,
  DA: Clone + 'static,
  ER: From<crate::Error> + 'static,
  EX: Clone + Executor + 'static,
  RC: Clone + Fn() -> Result<EX::LocalRuntime, ER> + 'static,
  RNG: CryptoRng + CryptoSeedableRng + 'static,
  TCX: TlsCtxSk + 'static,
{
  /// Starts the server distributing connections across multiple tasks.
  ///
  /// You must call this method from within an existing async environment. Preferably, a
  /// multi-thread environment.
  #[inline]
  pub async fn run(mut self, addr: &str) -> Result<(), ER>
  where
    DA: Send,
    EC: Send,
    EX::SpawnFuture<()>: Send,
    EN: EndpointNode<DA, ER, LocalStream<EX, TCX>, auto(..): Send, manual(..): Send>
      + Send
      + Sync
      + 'static,
    ER: Send,
    EX: Send,
    M: Middleware<DA, ER, req(..): Send, res(..): Send> + Send + Sync + 'static,
    M::Aux: Send,
    RNG: Send,
    TCX: Send + Sync,
    <EX as Executor>::TcpStream: Send,
    <EX::TcpStream as Stream>::ReadHalfOwned: Send,
    <EX::TcpStream as Stream>::WriteHalfOwned: Send,
    <EX::TcpStream as StreamReader>::read(..): Send,
    <EX::TcpStream as StreamWriter>::write_all(..): Send,
    <EX::TcpStream as StreamWriter>::write_all_vectored(..): Send,
    <<EX::TcpStream as Stream>::ReadHalfOwned as StreamReader>::read(..): Send,
    <<EX::TcpStream as Stream>::WriteHalfOwned as StreamWriter>::write_all(..): Send,
    <<EX::TcpStream as Stream>::WriteHalfOwned as StreamWriter>::write_all_vectored(..): Send,
  {
    let http_router = Arc::new(self.http_router);
    let uri = Uri::new(addr);
    let listener = EX::TcpListener::bind(uri.hostname_with_implied_port(), self.tcp_params).await?;
    let xorshift = &mut Xorshift64::from_simple_seed()?;
    loop {
      let Ok(cp) = conn_params(
        (&self.data, &self.error_cb, &self.executor, self.hrc),
        (&mut self.rng, self.tcp_params, &self.tls_config),
        (&http_router, &listener, xorshift),
      )
      .await
      else {
        continue;
      };
      let conn_fut = async move {
        let fut = http2::<EX, _, _>(cp.hrc, cp.rng, cp.stream, cp.tls_config, cp.xorshift);
        let (frame_reader, http2, ip) = match fut.await {
          Err(err) => {
            (cp.error_cb)(err.into());
            return;
          }
          Ok(elem) => elem,
        };
        let _frame_reader_jh = cp.executor.spawn(frame_reader);
        loop {
          let (server_stream, route) = match http2
            .stream(|mut req, _| stream_cb::<DA, EN, ER, EX, M, TCX>(&cp.http_router, &mut req))
            .await
          {
            Ok(Some(el)) => el,
            Ok(None) => break,
            Err(err) => {
              http2.send_go_away(Http2ErrorCode::NoError).await;
              (cp.error_cb)(err.into());
              break;
            }
          };
          let stream_data = cp.data.clone();
          let stream_error_cb = cp.error_cb.clone();
          let stream_http_router = cp.http_router.clone();
          let _stream_jh = cp.executor.spawn(stream_fut::<DA, EC, EN, ER, EX, M, TCX>(
            ip,
            route,
            server_stream,
            stream_data,
            stream_error_cb,
            stream_http_router,
          ));
        }
      };
      let _conn_jh = self.executor.spawn(conn_fut);
    }
  }

  /// Starts the server using a runtime-per-thread architecture.
  ///
  /// Contrary to the other methods, this method internally creates a runtime according to the
  /// specified `local_runtimes` value.
  ///
  /// You must call this method inside the main thread to allow the interruption of the remaining
  /// threads once an error arises.
  #[cfg(feature = "std")]
  #[inline]
  pub fn run_in_threads(mut self, addr: &str) -> Result<(), ER>
  where
    DA: Send,
    EC: Send,
    EN: EndpointNode<DA, ER, LocalStream<EX, TCX>> + Send + Sync + 'static,
    ER: Send,
    EX: Send,
    M: Middleware<DA, ER> + Send + Sync + 'static,
    M::Aux: Send,
    RC: Send,
    RNG: Send,
    TCX: Send + Sync,
  {
    use crate::collections::VectorUsize;
    use alloc::string::String;

    let runtimes = if let Some(elem) = self.local_runtimes {
      elem.get()
    } else {
      std::thread::available_parallelism().map_err(crate::Error::from)?.get()
    };
    let http_router = Arc::new(self.http_router);
    let mut join_handles = VectorUsize::<std::thread::JoinHandle<Result<(), ER>>>::new();
    for _ in 0..runtimes {
      let thread_data = self.data.clone();
      let thread_error_cb = self.error_cb.clone();
      let thread_executor = self.executor.clone();
      let thread_hrc = self.hrc;
      let thread_http_router = http_router.clone();
      let thread_local_runtime_cb = self.local_runtime_cb.clone();
      let mut thread_rng = RNG::from_crypto_rng(&mut self.rng)?;
      let thread_tcp_params = self.tcp_params;
      let thread_tls_config = self.tls_config.clone();
      let thread_uri = Uri::new(String::from(addr));
      join_handles.push(std::thread::spawn(move || {
        let lc = Arc::new(thread_local_runtime_cb()?);
        lc.block_on(async {
          let hostname = thread_uri.hostname_with_implied_port();
          let listener = EX::TcpListener::bind(hostname, thread_tcp_params).await?;
          let xorshift = &mut Xorshift64::from_simple_seed()?;
          loop {
            let Ok(cp) = conn_params(
              (&thread_data, &thread_error_cb, &thread_executor, thread_hrc),
              (&mut thread_rng, thread_tcp_params, &thread_tls_config),
              (&thread_http_router, &listener, xorshift),
            )
            .await
            else {
              continue;
            };
            let conn_runtime = lc.clone();
            let _conn_jh = thread_executor.spawn_local(
              async move {
                let fut = http2::<EX, _, _>(cp.hrc, cp.rng, cp.stream, cp.tls_config, cp.xorshift);
                let (frame_reader, http2, ip) = match fut.await {
                  Err(err) => {
                    (cp.error_cb)(err.into());
                    return;
                  }
                  Ok(elem) => elem,
                };
                let _frame_reader_jh = cp.executor.spawn_local(frame_reader, &conn_runtime);
                loop {
                  let (server_stream, route) = match http2
                    .stream(|mut req, _| {
                      stream_cb::<DA, EN, ER, EX, M, TCX>(&cp.http_router, &mut req)
                    })
                    .await
                  {
                    Ok(Some(el)) => el,
                    Ok(None) => break,
                    Err(err) => {
                      http2.send_go_away(Http2ErrorCode::NoError).await;
                      (cp.error_cb)(err.into());
                      break;
                    }
                  };
                  let stream_data = cp.data.clone();
                  let stream_error_cb = cp.error_cb.clone();
                  let stream_http_router = cp.http_router.clone();
                  let _stream_jh = cp.executor.spawn_local(
                    stream_fut::<DA, EC, EN, ER, EX, M, TCX>(
                      ip,
                      route,
                      server_stream,
                      stream_data,
                      stream_error_cb,
                      stream_http_router,
                    ),
                    &conn_runtime,
                  );
                }
              },
              &lc,
            );
          }
        })
      }))?;
    }
    for join_handle in join_handles {
      join_handle.join().map_err(crate::Error::from)??;
    }
    Ok(())
  }

  /// Starts the server handling all connections on the current thread.
  ///
  /// You must call this method from within an existing async environment.
  #[inline]
  pub async fn run_local(mut self, addr: &str, lc: Arc<EX::LocalRuntime>) -> Result<(), ER>
  where
    EN: EndpointNode<DA, ER, LocalStream<EX, TCX>> + 'static,
    M: Middleware<DA, ER> + 'static,
  {
    let http_router = Arc::new(self.http_router);
    let uri = Uri::new(addr);
    let listener = EX::TcpListener::bind(uri.hostname_with_implied_port(), self.tcp_params).await?;
    let xorshift = &mut Xorshift64::from_simple_seed()?;
    loop {
      let Ok(cp) = conn_params(
        (&self.data, &self.error_cb, &self.executor, self.hrc),
        (&mut self.rng, self.tcp_params, &self.tls_config),
        (&http_router, &listener, xorshift),
      )
      .await
      else {
        continue;
      };
      let conn_lc = lc.clone();
      let _conn_jh = self.executor.spawn_local(
        async move {
          let fut = http2::<EX, _, _>(cp.hrc, cp.rng, cp.stream, cp.tls_config, cp.xorshift);
          let (frame_reader, http2, ip) = match fut.await {
            Err(err) => {
              (cp.error_cb)(err.into());
              return;
            }
            Ok(elem) => elem,
          };
          let _frame_reader_jh = cp.executor.spawn_local(frame_reader, &conn_lc);
          loop {
            let (server_stream, route) = match http2
              .stream(|mut req, _| stream_cb::<DA, EN, ER, EX, M, TCX>(&cp.http_router, &mut req))
              .await
            {
              Ok(Some(el)) => el,
              Ok(None) => break,
              Err(err) => {
                http2.send_go_away(Http2ErrorCode::NoError).await;
                (cp.error_cb)(err.into());
                break;
              }
            };
            let stream_data = cp.data.clone();
            let stream_error_cb = cp.error_cb.clone();
            let stream_http_router = cp.http_router.clone();
            let _stream_jh = cp.executor.spawn_local(
              stream_fut::<DA, EC, EN, ER, EX, M, TCX>(
                ip,
                route,
                server_stream,
                stream_data,
                stream_error_cb,
                stream_http_router,
              ),
              &conn_lc,
            );
          }
        },
        &*lc,
      );
    }
  }
}

struct ConnParams<DA, EC, EN, ER, EX, M, RNG, TCX>
where
  EX: Executor,
{
  data: DA,
  error_cb: EC,
  executor: EX,
  hrc: HttpRecvParams,
  http_router: Arc<HttpRouter<DA, EN, ER, M, LocalStream<EX, TCX>>>,
  rng: RNG,
  stream: EX::TcpStream,
  tls_config: Arc<TlsConfig<TCX>>,
  xorshift: Xorshift64,
}

#[inline]
async fn conn_params<DA, EC, EN, ER, EX, M, RNG, TCX>(
  (data, error_cb, executor, hrc): (&DA, &EC, &EX, HttpRecvParams),
  (rng, tcp_params, tls_config): (&mut RNG, TcpParams, &Arc<TlsConfig<TCX>>),
  (http_router, listener, xorshift): (
    &Arc<HttpRouter<DA, EN, ER, M, LocalStream<EX, TCX>>>,
    &EX::TcpListener,
    &mut Xorshift64,
  ),
) -> crate::Result<ConnParams<DA, EC, EN, ER, EX, M, RNG, TCX>>
where
  EC: Clone,
  DA: Clone,
  EX: Clone + Executor,
  RNG: CryptoRng + CryptoSeedableRng,
  TCX: TlsCtx,
{
  Ok(ConnParams {
    data: data.clone(),
    error_cb: error_cb.clone(),
    executor: executor.clone(),
    hrc,
    http_router: http_router.clone(),
    rng: RNG::from_crypto_rng(rng)?,
    stream: listener.accept(tcp_params).await?.0,
    tls_config: tls_config.clone(),
    xorshift: Xorshift64::from_rng(xorshift)?,
  })
}

#[inline]
async fn http2<EX, RNG, TCX>(
  hrc: HttpRecvParams,
  mut rng: RNG,
  stream: EX::TcpStream,
  tls_config: Arc<TlsConfig<TCX>>,
  mut xorshift: Xorshift64,
) -> crate::Result<(impl Future<Output = ()>, Http2<WriteHalf<EX>, TCX, false>, IpAddr)>
where
  EX: Executor,
  RNG: CryptoRng,
  TCX: TlsCtxSk,
{
  let ip = stream.peer_addr()?.ip();
  let tar = TlsAcceptor::new(&*tls_config, &mut rng, stream).accept().await?;
  let split = tar.tls_stream.into_split()?;
  let tuple = Http2::accept(Http2Buffer::new(&mut xorshift), hrc, split).await?;
  Ok((tuple.0, tuple.1, ip))
}

#[inline]
fn log_req(_peer: &IpAddr, _req: &Request<MsgBufferString>) {
  let _method = _req.method.strings().custom[0];
  let _path = _req.msg_data.uri.path();
  _debug!(r#"{_peer} "{_method} {_path}""#,);
}

#[inline]
async fn send_response<ER, EX, TCX>(
  server_stream: &mut LocalStream<EX, TCX>,
  mut msg_data: MsgBufferString,
  status: StatusCode,
) -> Result<(), ER>
where
  ER: From<crate::Error>,
  EX: Executor,
  TCX: TlsCtx,
{
  // Only requests use/fill `uri` and because of that, responses take onwership of it to use the
  // pre-allocated bytes for encoding.
  let enc_buffer = mem::take(&mut msg_data.uri).into_inner();
  let _ = server_stream
    .send_res(&mut enc_buffer.into_bytes().try_into()?, Response::new(msg_data, status))
    .await?;
  Ok(())
}

#[inline]
fn stream_cb<DA, EN, ER, EX, M, TCX>(
  http_router: &HttpRouter<DA, EN, ER, M, LocalStream<EX, TCX>>,
  req: &mut Request<&mut MsgBufferString>,
) -> Result<StreamRoute, ER>
where
  ER: From<crate::Error>,
  EX: Executor,
  TCX: TlsCtx,
{
  let hrc = http_router.router().find(req.msg_data.uri.path())?.data();
  let mut steps = *hrc.steps();
  Ok(if let Ok(leaf) = HttpRouterNode::find_by_method(hrc.leafs(), req.method) {
    steps.push(*leaf)?;
    match leaf.om {
      OperationMode::Auto => StreamRoute::Auto { steps },
      OperationMode::Manual => {
        StreamRoute::Manual { req: Request::new(req.method, mem::take(req.msg_data)), steps }
      }
    }
  } else {
    StreamRoute::Unmatched { steps }
  })
}

#[inline]
async fn stream_fut<DA, EC, EN, ER, EX, M, TCX>(
  ip: IpAddr,
  route: Result<StreamRoute, ER>,
  mut server_stream: LocalStream<EX, TCX>,
  stream_data: DA,
  stream_error_cb: EC,
  stream_http_router: Arc<HttpRouter<DA, EN, ER, M, LocalStream<EX, TCX>>>,
) where
  EC: Fn(ER),
  EN: EndpointNode<DA, ER, LocalStream<EX, TCX>>,
  ER: From<crate::Error>,
  EX: Executor,
  M: Middleware<DA, ER>,
  TCX: TlsCtx,
{
  let stream_fun = async {
    match route? {
      StreamRoute::Auto { steps } => {
        let method = server_stream.method();
        let (hrs, msg_data) = server_stream.recv_req().await?;
        if let Http2RecvStatus::ClosedConnection | Http2RecvStatus::ClosedStream(_) = hrs {
          return Ok(());
        }
        let req = msg_data.into_request(method);
        log_req(&ip, &req);
        let mut auto_stream = AutoStream::new(stream_data, ip, server_stream.protocol(), req);
        let status = match stream_http_router.auto(&mut auto_stream, (0, &steps)).await {
          Ok(status) => status,
          Err(err) => {
            auto_stream.req.clear();
            send_response::<ER, EX, TCX>(
              &mut server_stream,
              auto_stream.req.msg_data,
              StatusCode::InternalServerError,
            )
            .await?;
            return Err(err);
          }
        };
        send_response::<ER, EX, TCX>(&mut server_stream, auto_stream.req.msg_data, status).await?;
      }
      StreamRoute::Manual { req, steps } => {
        log_req(&ip, &req);
        let manual_stream = ManualStream {
          data: stream_data,
          peer: ip,
          protocol: server_stream.protocol(),
          req,
          stream: server_stream.clone(),
        };
        stream_http_router.manual(manual_stream, (0, &steps)).await?;
      }
      StreamRoute::Unmatched { steps } => {
        let method = server_stream.method();
        let (hrs, msg_data) = server_stream.recv_req().await?;
        if let Http2RecvStatus::ClosedConnection | Http2RecvStatus::ClosedStream(_) = hrs {
          return Ok(());
        }
        let req = msg_data.into_request(method);
        log_req(&ip, &req);
        let mut auto_stream = AutoStream::new(stream_data, ip, server_stream.protocol(), req);
        let status = match stream_http_router.auto(&mut auto_stream, (0, &steps)).await {
          Ok(status) => status,
          Err(err) => {
            auto_stream.req.clear();
            send_response::<ER, EX, TCX>(
              &mut server_stream,
              auto_stream.req.msg_data,
              StatusCode::InternalServerError,
            )
            .await?;
            return Err(err);
          }
        };
        if status == StatusCode::MethodNotAllowed {
          auto_stream.req.clear();
        }
        send_response::<ER, EX, TCX>(&mut server_stream, auto_stream.req.msg_data, status).await?;
      }
    }
    Ok::<_, ER>(())
  };
  let stream_fun_rslt = stream_fun.await;
  let _rslt = server_stream.common().clear().await;
  if let Err(err) = stream_fun_rslt {
    stream_error_cb(err);
  }
}
