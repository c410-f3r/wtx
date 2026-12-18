//! testssl

use wtx::{
  http::http2_server_framework::{Http2ServerFramework, HttpRouter, VerbatimParams, get},
  tls::TlsConfig,
};

pub static PUBLIC_KEY: &[u8] = include_bytes!("../../../.certs/ee-chain.pem");
pub static SECRET_KEY: &[u8] = include_bytes!("../../../.certs/ee-secret.pem");

fn main() -> wtx::Result<()> {
  Http2ServerFramework::tokio(TlsConfig::from_keys_pem(PUBLIC_KEY, SECRET_KEY)?)?
    .set_http_router(HttpRouter::from_paths(wtx::paths!(("/", get(root)),))?)
    .run_in_threads("0.0.0.0:9000")
}

async fn root() -> wtx::Result<VerbatimParams> {
  Ok(VerbatimParams::default())
}
