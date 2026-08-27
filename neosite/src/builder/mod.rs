#![allow(warnings)]
use crate::config::Config;
use crate::utils::*;
//use anyhow::Result;
use crate::error::Error;
use chrono::{DateTime, Local};
use thiserror::Error;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tower_livereload::Reloader;
use tracing::info;

pub struct Builder {
  config: Config,
  reloader: Reloader,
  rx: mpsc::Receiver<DateTime<Local>>,
}

impl Builder {
  pub fn new(
    config: Config,
    rx: mpsc::Receiver<DateTime<Local>>,
    reloader: Reloader,
  ) -> Result<Builder, Error> {
    Ok(Builder {
      config,
      reloader,
      rx,
    })
  }

  // let input = std::fs::read_to_string("content/index.neo")?;
  // let result = parse(&input);

  pub async fn init(&mut self) -> Result<(), Error> {
    info!("Initializing Builder");
    let _ =
      build_site(self.config.clone(), self.reloader.clone()).await;
    let mut build_process_handle: Option<JoinHandle<()>> = None;
    while self.rx.recv().await.is_some() {
      let build_config = self.config.clone();
      let build_reloader = self.reloader.clone();
      if let Some(ref handle) = build_process_handle
        && handle.is_finished()
      {
        build_process_handle = None;
      }
      if build_process_handle.is_none() {
        build_process_handle = Some(tokio::spawn(async move {
          let _ = build_site(build_config, build_reloader).await;
        }));
      } else {
        build_process_handle.unwrap().abort();
        build_process_handle = Some(tokio::spawn(async move {
          let _ = build_site(build_config, build_reloader).await;
        }));
      }
    }
    Ok(())
  }
}
