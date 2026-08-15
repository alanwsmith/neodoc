pub mod block;
pub mod shorthand;
pub mod support_auto;
pub mod test_runner;
pub mod text;
pub mod utils;

use anyhow::Result;
use neodoc_config_maker::NeoConfig;

fn main() -> Result<()> {
  println!("Code Maker - Commencing Run");
  let config = NeoConfig::new();
  utils::empty_dirs::empty_dirs()?;
  shorthand::make_shorthand_mod_file(&config)?;
  shorthand::basic::make_basic_shorthands(&config)?;
  test_runner::test_map::make_test_map(&config)?;
  text::make_text_mod_file(&config)?;
  block::make_block_mod_file(&config)?;
  support_auto::make_all_single_shorthand_tokens::make_all_single_shorthand_tokens(&config)?;
  println!("Process complete.");
  Ok(())
}

// pub mod escaped_extra_characters;
// pub mod escaped_shorthand_characters;
// pub mod excaped_backslash_characters;
// pub mod get_env;
// // pub mod shorthands;
// pub mod single_shorthand_characters;

// use crate::escaped_extra_characters::escaped_extra_characters;
// use crate::escaped_shorthand_characters::escaped_shorthand_characters;
// use crate::excaped_backslash_characters::escaped_backslash_characters;
// // use crate::shorthands::*;
// use crate::single_shorthand_characters::single_shorthand_characters;

// escaped_backslash_characters(&config)?;
// escaped_extra_characters(&config)?;
// escaped_shorthand_characters(&config)?;
// single_shorthand_characters(&config)?;

// let config = NeoConfig::new(Some("../neodoc/src/shorthand"));
// shorthands::make_shorthand_mod::make_shorthand_mod(&config)?;
// shorthands::make_shorthand_text::make_shorthand_text(&config)?;

//
