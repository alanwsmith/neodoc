pub mod builder;
pub mod config;
pub mod error;
pub mod logger;
pub mod server;
pub mod utils;

use crate::error::Error;
use crate::logger::Logger;
use crate::server::Server;
use tracing::info;
use tracing::metadata::LevelFilter;

#[tokio::main]

async fn main() -> Result<(), Error> {
  let _log_guards =
    Logger::setup().with_stdout(LevelFilter::INFO).init();

  info!("Starting");

  let server = Server::new();

  let server_handle = tokio::spawn(async move {
    let _ = server.init().await;
  });
  server_handle.await.unwrap();

  println!("Hello, world!");
  Ok(())
}
