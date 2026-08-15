pub mod block;
pub mod normal_text;
pub mod section;
pub mod sections;
pub mod shorthand;
pub mod text;
pub mod text_shorthand_character;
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
  block::make_block_tests(&config)?;
  normal_text::make_normal_text_ok_tests(&config)?;
  sections::make_sections_tests(&config)?;
  section::make_section_tests(&config)?;
  shorthand::basic::make_basic_shorthand_tests(&config)?;
  text::make_text_tests(&config)?;
  text_shorthand_character::make_text_shorthand_character_tests(
    &config,
  )?;

  //  shorthands::basic::make_basic_shorthand_tests(&config)?;

  // shorthands::basic::tag::ok::just_text::just_text(&config);

  // build_output_dirs(&config)?;

  // escaped_embedded_shorthand_characters(&config)?;
  // escaped_multi_shorthand_characters(&config)?;
  // escaped_stand_alone_shorthand_characters(&config)?;
  // single_embedded_shorthand_characters(&config)?;
  // single_stand_alone_shorthand_characters(&config)?;

  // //
  // shorthands::defaults::shorthand::empty_tag::empty_tag(&config);

  // //
  // // shorthands::defaults::text::err::empty::empty(&config);
  // shorthands::defaults::text::single_word::single_word(&config);
  // shorthands::defaults::text::multiple_words::multiple_words(
  //   &config,
  // );

  Ok(())
}

// pub mod escaped_embedded_shorthand_characters;
// pub mod escaped_multi_shorthand_characters;
// pub mod escaped_stand_alone_shorthand_characters;
// pub mod single_embedded_shorthand_characters;
// pub mod single_stand_alone_shorthand_characters;
// use crate::escaped_embedded_shorthand_characters::escaped_embedded_shorthand_characters;
// use crate::escaped_multi_shorthand_characters::escaped_multi_shorthand_characters;
// use crate::escaped_stand_alone_shorthand_characters::escaped_stand_alone_shorthand_characters;
// use crate::single_embedded_shorthand_characters::single_embedded_shorthand_characters;
// use crate::single_stand_alone_shorthand_characters::single_stand_alone_shorthand_characters;
// IN PROGRESS: Add tests for extra characters from config
// IN PROGRESS: Add tests for backslash character from config
