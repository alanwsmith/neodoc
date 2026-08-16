pub mod err_tests;
pub mod ok_auto_shorthand_tests;
pub mod ok_tests;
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
    "setions",
    "shorthand",
    "span",
    "text",
    "wrapper",
  ];

  err_tests::deploy(&config, &keys)?;
  ok_tests::deploy(&config, &keys)?;
  ok_auto_shorthand_tests::deploy(&config, &keys)?;

  // block::deploy_block(&config)?;
  // sections::make_sections_tests(&config)?;
  // section::make_section_tests(&config)?;
  // shorthand::deploy_shorthand(&config)?;
  // text::deploy_text(&config)?;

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
