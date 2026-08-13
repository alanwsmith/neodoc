#![allow(unused)]
pub mod escaped_extra_characters;
pub mod escaped_shorthand_characters;
pub mod excaped_backslash_characters;
pub mod get_env;
pub mod neo_config;
pub mod shorthands;
pub mod single_shorthand_characters;

use crate::escaped_extra_characters::escaped_extra_characters;
use crate::escaped_shorthand_characters::escaped_shorthand_characters;
use crate::excaped_backslash_characters::escaped_backslash_characters;
use crate::neo_config::NeoConfig;
use crate::shorthands::make_shorthand_mod_files::make_shorthand_mod_files;
use crate::single_shorthand_characters::single_shorthand_characters;
use anyhow::Result;

fn main() -> Result<()> {
  println!("Code Maker - Commencing Run");
  let config = NeoConfig::new(Some("../neodoc/src/text"));
  // escaped_backslash_characters(&config)?;
  // escaped_extra_characters(&config)?;
  // escaped_shorthand_characters(&config)?;
  // single_shorthand_characters(&config)?;

  let config = NeoConfig::new(Some("../neodoc/src/shorthand"));
  make_shorthand_mod_files(&config)?;

  println!("Process complete.");
  Ok(())
}
