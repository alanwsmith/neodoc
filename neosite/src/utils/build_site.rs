#![allow(warnings)]
use crate::config::Config;
//use crate::report::*;
use crate::error::Error;
use crate::utils::*;
use tower_livereload::Reloader;
use tracing::info;

pub async fn build_site(
  config: Config,
  reloader: Reloader,
) -> Result<(), Error> {
  info!("Building Site");

  // let mut report = Report::new();
  // match transform_files(&config, &mut report).await {
  //   Ok(_) => (),
  //   Err(e) => {
  //     dbg!(e);
  //   }
  // }
  // match copy_raw_files(&config).await {
  //   Ok(_) => (),
  //   Err(e) => {
  //     dbg!(e);
  //   }
  // };
  // match copy_asset_files(&config).await {
  //   Ok(_) => (),
  //   Err(e) => {
  //     dbg!(e);
  //   }
  // }

  // match make_og_images(&config).await {
  //   Ok(_) => (),
  //   Err(e) => {
  //     dbg!(e);
  //   }
  // }

  // let report_content = serde_json::to_string(&report)?;
  // let report_path = config.reports_dir().join("build-report.json");
  // write_file_with_mkdir(&report_path, &report_content)?;

  // TODO: Add step to remove any files that weren't
  // copied over in this run (as opposed to clearing
  // the directory first. The idea being to allow
  // files to stay were they are instead of having
  // to copy them when you get to a caching setup)
  //
  // TODO: Generate Error Report

  // info!("Build complete. Reloading browser.");
  // reloader.reload();

  Ok(())
}
