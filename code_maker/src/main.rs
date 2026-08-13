#![allow(unused)]
pub mod escaped_extra_characters;
pub mod escaped_shorthand_characters;
pub mod excaped_backslash_characters;
pub mod get_env;
pub mod shorthand_makers;
pub mod single_shorthand_characters;

use crate::escaped_extra_characters::escaped_extra_characters;
use crate::escaped_shorthand_characters::escaped_shorthand_characters;
use crate::excaped_backslash_characters::escaped_backslash_characters;
use crate::shorthand_makers::make_basic_shorthands::make_basic_shorthands;
use crate::single_shorthand_characters::single_shorthand_characters;
use anyhow::Result;
use neodoc::neo_config::NeoConfig;

fn main() -> Result<()> {
  println!("Making code files");
  let config = NeoConfig::new(Some("../neodoc/src/text"));
  // escaped_backslash_characters(&config)?;
  // escaped_extra_characters(&config)?;
  // escaped_shorthand_characters(&config)?;
  // single_shorthand_characters(&config)?;

  make_basic_shorthands(&config)?;

  println!("Process complete.");
  Ok(())
}
