#![allow(unused)]
pub mod build_output_dirs;
pub mod escaped_embedded_shorthand_characters;
pub mod escaped_multi_shorthand_characters;
pub mod escaped_stand_alone_shorthand_characters;
pub mod get_env;
pub mod shorthands;
pub mod single_embedded_shorthand_characters;
pub mod single_stand_alone_shorthand_characters;

use crate::build_output_dirs::build_output_dirs;
use crate::escaped_embedded_shorthand_characters::escaped_embedded_shorthand_characters;
use crate::escaped_multi_shorthand_characters::escaped_multi_shorthand_characters;
use crate::escaped_stand_alone_shorthand_characters::escaped_stand_alone_shorthand_characters;
use crate::single_embedded_shorthand_characters::single_embedded_shorthand_characters;
use crate::single_stand_alone_shorthand_characters::single_stand_alone_shorthand_characters;
use anyhow::Result;
use neodoc_config_maker::NeoConfig;

// IN PROGRESS: Add tests for extra characters from config
// IN PROGRESS: Add tests for backslash character from config

fn main() -> Result<()> {
  let config =
    NeoConfig::new(Some("../website/content/tests/fixtures"));

  build_output_dirs(&config)?;

  // escaped_embedded_shorthand_characters(&config)?;
  // escaped_multi_shorthand_characters(&config)?;
  // escaped_stand_alone_shorthand_characters(&config)?;
  // single_embedded_shorthand_characters(&config)?;
  // single_stand_alone_shorthand_characters(&config)?;

  shorthands::defaults::shorthand::just_text::just_text(&config);
  shorthands::defaults::shorthand::empty_tag::empty_tag(&config);

  shorthands::defaults::text::single_word::single_word(&config);
  shorthands::defaults::text::multiple_words::multiple_words(
    &config,
  );

  Ok(())
}
