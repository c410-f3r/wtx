use crate::{
  http::{
    SessionManager, SessionState, SessionStore, StatusCode,
    http2_server_framework::{StateClean, VerbatimParams},
  },
  misc::{Lease, LeaseMut},
  pool::{ResourceManager, SimplePool},
  rng::CryptoRng,
};

/// Differently from log-ins, log-outs are similar enough to provide a common endpoint.
///
/// # Important
///
/// You can peek the internal implementation to create your own log-out endpoint. However, there
/// are two very important things.
///
/// * Do not clear response headers because that is what erases HTTP-only cookies in the client.
/// * Function must be placed in the same layer where the session middleware is located.
///
#[cfg_attr(feature = "macros", doc = "```rust")]
#[cfg_attr(not(feature = "macros"), doc = "```ignore")]
/// use wtx::{
///   collections::VectorU16,
///   http::{
///     SessionManager, SessionMiddleware, SessionState,
///     http2_server_framework::{HttpRouter, log_out, post},
///   },
///   pool::SimplePool
/// };
///
/// #[derive(wtx::Lease)]
/// struct Data {
///   session_manager: SessionManager<u32, wtx::Error, wtx::rng::ChaCha20>,
///   session_state: Option<SessionState<u32>>,
///   session_store: SimplePool<()>,
/// }
///
/// fn run(
///   session_manager: SessionManager<u32, wtx::Error, wtx::rng::ChaCha20>,
///   session_store: SimplePool<()>,
/// ) {
///   let _: HttpRouter<Data, _, wtx::Error, _, ()> = HttpRouter::new(
///     wtx::paths!(("/some-path/log-out", post(log_out))),
///     SessionMiddleware::new(VectorU16::new(), session_manager, session_store),
///   )
///   .unwrap();
/// }
/// ```
#[inline]
pub async fn log_out<CS, D, E, RM, RNG>(state: StateClean<'_, D>) -> Result<VerbatimParams, E>
where
  D: Lease<SessionManager<CS, E, RNG>> + Lease<SimplePool<RM>> + LeaseMut<Option<SessionState<CS>>>,
  E: From<crate::Error>,
  RM: ResourceManager<CreateAux = (), Error = E, RecycleAux = ()>,
  RM::Resource: SessionStore<CS, E>,
  RNG: CryptoRng,
{
  let session_manager = SessionManager::clone(state.data.lease());
  let session_store = SimplePool::clone(state.data.lease());
  session_manager
    .delete_session_cookie(
      &mut state.req.msg_data,
      state.data.lease_mut(),
      &mut ***session_store.get_with_unit().await?,
    )
    .await?;
  Ok(VerbatimParams(StatusCode::Ok))
}
