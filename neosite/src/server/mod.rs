#![allow(warnings)]
use crate::error::Error;
use axum::Router;
use neodoc::parser::parse;
use std::path::PathBuf;
use tower_http::services::ServeDir;

pub struct Server {
  // config: Config,
  // live_reload: LiveReloadLayer,
}

impl Server {
  pub fn new() -> Server {
    Server {
      // config,
      // live_reload,
    }
  }

  pub async fn init(self) -> Result<(), Error> {
    // info!(
    //   "Initializing Site Server at: 127.0.0.1:{}",
    //   self.config.site_port()
    // );
    let service = ServeDir::new(PathBuf::from("_site"))
      .append_index_html_on_directories(true);
    let app = Router::new().fallback_service(service);
    //   .layer(self.live_reload);
    let listener = tokio::net::TcpListener::bind(format!(
      "127.0.0.1:{}",
      "5757"
    ))
    .await
    .unwrap();
    axum::serve(listener, app).await.unwrap();
    Ok(())
  }
}
