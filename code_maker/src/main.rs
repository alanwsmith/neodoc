pub mod get_env;
pub mod make_escaped_character_file;
pub mod make_escaped_extra_character_file;
pub mod make_single_character_file;

use crate::make_escaped_character_file::make_escaped_character_file;
use crate::make_escaped_extra_character_file::make_escaped_extra_character_file;
use crate::make_single_character_file::make_single_character_file;
use anyhow::Result;
use neodoc::neo_config::NeoConfig;

fn main() -> Result<()> {
  println!("Making code files");
  let config = NeoConfig::new(Some("../neodoc/src/content"));
  make_single_character_file(&config)?;
  make_escaped_character_file(&config)?;
  make_escaped_extra_character_file(&config)?;
  println!("Process complete.");
  Ok(())
}
