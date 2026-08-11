pub mod build_output_dirs;
pub mod get_env;
pub mod make_single_character_tests;

use anyhow::Result;
use neodoc::neo_config::NeoConfig;
use std::path::PathBuf;

// #[derive(Debug)]
// #[allow(unused)]
// pub struct TestBuilder {
//   config: NeoConfig,
//   output_root: PathBuf,
// }

// impl TestBuilder {
//   fn new(output_root: &str) -> TestBuilder {
//     let config = NeoConfig::new();
//     TestBuilder {
//       config,
//       output_root: PathBuf::from(output_root),
//     }
//   }
// }

fn main() -> Result<()> {
  let config =
    NeoConfig::new(Some("../website/content/tests/fixtures"));
  dbg!(config.token_list());

  // let tb = TestBuilder::new("../website/content/tests/fixtures");
  // tb.build_output_dirs()?;
  // dbg!(tb.config.token_list());
  // tb.make_single_character_tests()?;
  Ok(())
}
