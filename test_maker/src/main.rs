pub mod build_output_dirs;
pub mod get_env;
pub mod make_single_character_tests;

use crate::build_output_dirs::build_output_dirs;
use crate::make_single_character_tests::make_single_character_tests;
use anyhow::Result;
use neodoc::neo_config::NeoConfig;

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
  build_output_dirs(&config)?;
  make_single_character_tests(&config)?;
  Ok(())
}
