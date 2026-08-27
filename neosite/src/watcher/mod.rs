use crate::error::Error;
use chrono::{DateTime, Local};
use itertools::Itertools;
use notify::EventKind;
use notify::RecursiveMode;
use notify_debouncer_full::DebounceEventResult;
use notify_debouncer_full::new_debouncer;
use std::path::PathBuf;
use tokio::sync::mpsc::Sender;
use tokio::sync::mpsc::channel;
use tokio::time::Duration;
use tracing::info;

pub struct Watcher {
  builder_tx: Sender<DateTime<Local>>,
}

impl Watcher {
  pub fn new(builder_tx: Sender<DateTime<Local>>) -> Watcher {
    Watcher { builder_tx }
  }

  pub async fn init(self) -> Result<(), Error> {
    info!("Initializing Watcher:");
    let (watcher_tx, mut watcher_rx) =
      channel::<chrono::DateTime<chrono::Local>>(1);
    let mut debouncer = new_debouncer(
      Duration::from_millis(250),
      None,
      move |result: DebounceEventResult| match result {
        Ok(events) => {
          let paths: Vec<_> = events
            .iter()
            .filter_map(|e| match e.event.kind {
              EventKind::Create(..) => Some(e.paths.clone()),
              EventKind::Modify(..) => Some(e.paths.clone()),
              EventKind::Remove(..) => Some(e.paths.clone()),
              _ => None,
            })
            .flatten()
            .unique()
            .collect();
          if !paths.is_empty() {
            for p in paths.iter() {
              if let Some(ext) = p.extension()
                && (ext == "jpg"
                  || ext == "png"
                  || ext == "gif"
                  || ext == "webp"
                  || ext == "avif")
              {
                return;
              }
            }

            // TODO: Skip temporary files paths that end with
            // a `~` character.
            let local_tx = watcher_tx.clone();
            futures::executor::block_on(async move {
              let _ =
                local_tx.send(chrono::prelude::Local::now()).await;
            });
          }
        }
        Err(e) => println!("{:?}", e),
      },
    )
    .unwrap();
    // TODO: Remove this hard coding of the watch path
    debouncer
      .watch(PathBuf::from("content"), RecursiveMode::Recursive)
      .unwrap();
    while watcher_rx.recv().await.is_some() {
      let tx = self.builder_tx.clone();
      let _ = tx.send(chrono::prelude::Local::now()).await;
    }
    Ok(())
  }
}
