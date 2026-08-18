pub mod err_auto_shorthand;
pub mod err_auto_shorthand_token;
pub mod err_default;
pub mod ok_auto_shorthand;
pub mod ok_auto_shorthand_token;
pub mod ok_default;
pub mod utils;

use crate::utils::empty_dir::empty_dir;
use anyhow::Result;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

fn main() -> Result<()> {
  let config = NeoConfig::new();
  empty_dir(&PathBuf::from(
    "../website/content/tests/fixtures_auto",
  ))?;
  let keys = vec![
    "block",
    "section",
    "sections",
    "shorthand",
    "span",
    "text",
    "wrapper",
  ];
  err_default::deploy(&config, &keys)?;
  err_auto_shorthand::deploy(&config, &keys)?;
  err_auto_shorthand_token::deploy(&config, &keys)?;
  ok_default::deploy(&config, &keys)?;
  ok_auto_shorthand::deploy(&config, &keys)?;
  ok_auto_shorthand_token::deploy(&config, &keys)?;
  Ok(())
}
