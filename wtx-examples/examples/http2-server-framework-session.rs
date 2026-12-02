//! Sessions are carried in cookies and optionally persisted in an external store.
//!
//! This example illustrates an authentication system using Argon2 and PostgreSQL.
//!
//! ```sql
//! CREATE TABLE "user" (
//!   id INT NOT NULL PRIMARY KEY,
//!   email VARCHAR(128) NOT NULL,
//!   first_name VARCHAR(32) NOT NULL,
//!   password BYTEA NOT NULL,
//!   salt CHAR(32) NOT NULL
//! );
//! ALTER TABLE "user" ADD CONSTRAINT user__email__uq UNIQUE (email);
//!
//! CREATE TABLE _wtx.session_state (
//!   key VARCHAR(32) NOT NULL PRIMARY KEY,
//!   csrf VARCHAR(32) NOT NULL,
//!   expires_at BIGINT NOT NULL,
//!   expires_at_ub BIGINT NOT NULL,
//!   remember_me BOOLEAN NOT NULL,
//!   -- Native rust types always hardcode the name "custom_state". However, you can
//!   -- change the name of this field implementing "SessionCustomState".
//!   custom_state INT NOT NULL
//! );
//! ALTER TABLE _wtx.session_state ADD CONSTRAINT session_state__user__fk FOREIGN KEY (custom_state) REFERENCES "user" (id);
//! ```

use wtx::{
  collections::{VectorU16, VectorUsize},
  database::{DbClient, Record},
  executor::TokioExecutor,
  http::{
    MsgData, SessionManager, SessionMiddleware, SessionState, StatusCode,
    http2_server_framework::{
      DynParams, Http2ServerFramework, HttpRouter, State, StateClean, VerbatimParams, get, post,
    },
  },
  misc::argon2_pwd,
  pool::{PostgresRMDefault, SimplePool},
  rng::{ChaCha20, CryptoSeedableRng},
  secret::SecretStr,
  tls::{TlsConfig, TrustedCtx},
};
use wtx_examples::{PUBLIC_KEY, ROOT_CA, SECRET_KEY, host_from_args};

type DbPool = SimplePool<PostgresRMDefault<wtx::Error, TokioExecutor, TrustedCtx>>;
type LocalSessionManager = SessionManager<u32, wtx::Error, ChaCha20>;

fn main() -> wtx::Result<()> {
  let mut rng = ChaCha20::from_std_random()?;
  let db_pool = DbPool::new(
    4,
    PostgresRMDefault::tokio(
      ChaCha20::from_crypto_rng(&mut rng)?,
      TlsConfig::from_trust_anchors_pem([ROOT_CA])?,
      SecretStr::from_mut(String::from("postgres://USER:PASSWORD@localhost/DB_NAME").as_mut_str())?,
    )?,
  );
  let (cleaner, session_manager) = LocalSessionManager::builder()
    .build_generating_key(ChaCha20::from_crypto_rng(&mut rng)?, db_pool.clone())?;
  tokio::spawn(async move {
    if let Err(err) = cleaner.await {
      eprintln!("{err}");
    }
  });
  let tls_config = TlsConfig::from_keys_pem(PUBLIC_KEY, SECRET_KEY)?;
  let mut allowed_paths = VectorU16::new();
  allowed_paths.push("/login".try_into()?)?;
  let router = HttpRouter::new(
    wtx::paths!(("/login", post(login)), ("/logout", get(logout))),
    SessionMiddleware::new(allowed_paths, session_manager.clone(), db_pool.clone()),
  )?;
  Http2ServerFramework::new(TokioExecutor::default(), rng, tls_config)?
    .set_data(Data { db_pool, session_manager, session_state: None })
    .set_error_cb(|err| eprintln!("Error: {err}"))
    .set_http_router(router)
    .run_in_threads(&host_from_args())
}

async fn login(State { data, req }: State<'_, Data>) -> wtx::Result<DynParams> {
  let Data { db_pool, session_manager, session_state } = data;
  if session_state.is_some() {
    req.clear();
    return Ok(DynParams::Verbatim(StatusCode::Forbidden));
  }
  let user: UserLoginReq<'_> = serde_json::from_slice(req.msg_data.body())?;
  let mut pool_guard = db_pool.get_with_unit().await?;
  let record = pool_guard
    .execute_stmt_single(
      "SELECT id,first_name,password,salt FROM user WHERE email = $1",
      (user.email,),
    )
    .await?;
  let id = record.decode::<_, u32>(0)?;
  let first_name = record.decode::<_, &str>(1)?;
  let pw_db = record.decode::<_, &[u8]>(2)?;
  let salt = record.decode::<_, &str>(3)?;
  let pw_req =
    argon2_pwd::<32>(&mut VectorUsize::new(), user.password.as_bytes(), salt.as_bytes())?;
  req.clear();
  if pw_db != pw_req {
    return Ok(DynParams::ClearAll(StatusCode::Forbidden));
  }
  serde_json::to_writer(&mut req.msg_data.body, &UserLoginRes { id, name: first_name })?;
  drop(pool_guard);
  // CSRF tokens are already included in "x-csrf-token" headers so the returned value here is only
  // meant for inspection purposes.
  let _csrf = session_manager
    .set_session_cookie(&id, &mut req.msg_data, false, session_state, db_pool)
    .await?;
  Ok(DynParams::Verbatim(StatusCode::Ok))
}

async fn logout(StateClean { data, req }: StateClean<'_, Data>) -> wtx::Result<VerbatimParams> {
  let Data { db_pool, session_manager, session_state } = data;
  session_manager.delete_session_cookie(&mut req.msg_data, session_state, db_pool).await?;
  Ok(VerbatimParams(StatusCode::Ok))
}

#[derive(Clone, Debug, wtx::Lease)]
struct Data {
  db_pool: DbPool,
  session_manager: LocalSessionManager,
  session_state: Option<SessionState<u32>>,
}

#[derive(Debug, serde::Deserialize)]
struct UserLoginReq<'req> {
  email: &'req str,
  password: &'req str,
}

#[derive(Debug, serde::Serialize)]
struct UserLoginRes<'se> {
  id: u32,
  name: &'se str,
}
