pub mod builder;
pub mod config;
pub mod error;
pub mod logger;
pub mod report;
pub mod server;
pub mod utils;
pub mod watcher;

use crate::builder::Builder;
use crate::config::Config;
use crate::error::Error;
use crate::logger::Logger;
use crate::server::Server;
use crate::watcher::Watcher;
use chrono::{DateTime, Local};
use tokio::sync::mpsc;
use tower_livereload::LiveReloadLayer;
use tracing::info;
use tracing::metadata::LevelFilter;


#[tokio::main]
async fn main() -> Result<(), Error> {
  let _log_guards =
    Logger::setup().with_stdout(LevelFilter::INFO).init();
  info!("Initializing Static Site Builder");

  let config = Config::new()?;
  let (tx, rx) = mpsc::channel::<DateTime<Local>>(32);
  let live_reload = LiveReloadLayer::new();
  let reloader = live_reload.reloader();
  let watcher = Watcher::new(tx.clone());


  let mut builder =
    Builder::new(config.clone(), rx, reloader.clone())?;
  let server = Server::new(config.clone(), live_reload);
  tokio::spawn(async move {
    let _ = watcher.init().await;
  });
  tokio::spawn(async move {
    let _ = builder.init().await;
  });

  //let admin = Admin::new(config.clone());
  // tokio::spawn(async move {
  //   let _ = admin.init().await;
  // });

  let server_handle = tokio::spawn(async move {
    let _ = server.init().await;
  });
  server_handle.await.unwrap();
  Ok(())
}
