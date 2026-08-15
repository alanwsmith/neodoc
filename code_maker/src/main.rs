pub mod block_auto;
pub mod shorthand_auto;
pub mod support_auto;
pub mod test_runner_auto;
pub mod text_auto;
pub mod utils;

use anyhow::Result;
use neodoc_config_maker::NeoConfig;

fn main() -> Result<()> {
  println!("Code Maker - Commencing Run");
  let config = NeoConfig::new();
  utils::empty_dirs::empty_dirs()?;
  shorthand_auto::make_shorthand_mod_file(&config)?;
  shorthand_auto::basic::make_basic_shorthands(&config)?;
  test_runner_auto::test_map::make_test_map(&config)?;
  text_auto::make_text_mod_file(&config)?;
  text_auto::make_text_normal_file(&config)?;
  text_auto::make_text_escaped_file(&config)?;
  block_auto::make_block_mod_file(&config)?;
  support_auto::make_all_single_shorthand_tokens::make_all_single_shorthand_tokens(&config)?;
  support_auto::make_normal_text_characters::make_normal_text_characters(&config)?;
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
