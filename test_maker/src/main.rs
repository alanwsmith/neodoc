pub mod build_output_dirs;
pub mod get_env;
pub mod make_escaped_stand_alones;
pub mod make_single_embedded_characters;
pub mod make_single_stand_alone_character_tests;

use crate::build_output_dirs::build_output_dirs;
use crate::make_escaped_stand_alones::make_escaped_stand_alones;
use crate::make_single_embedded_characters::make_single_embedded_characters;
use crate::make_single_stand_alone_character_tests::make_single_stand_alone_character_tests;
use anyhow::Result;
use neodoc::neo_config::NeoConfig;

fn main() -> Result<()> {
  let config =
    NeoConfig::new(Some("../website/content/tests/fixtures"));
  build_output_dirs(&config)?;
  make_single_embedded_characters(&config)?;
  make_single_stand_alone_character_tests(&config)?;
  make_escaped_stand_alones(&config)?;
  Ok(())
}
