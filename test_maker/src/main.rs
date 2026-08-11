pub mod build_output_dirs;
pub mod get_env;
pub mod make_single_character_in_content_tests;

use crate::build_output_dirs::build_output_dirs;
use crate::make_single_character_in_content_tests::make_single_character_in_content_tests;
use anyhow::Result;
use neodoc::neo_config::NeoConfig;

fn main() -> Result<()> {
  let config =
    NeoConfig::new(Some("../website/content/tests/fixtures"));
  build_output_dirs(&config)?;
  make_single_character_in_content_tests(&config)?;
  Ok(())
}
