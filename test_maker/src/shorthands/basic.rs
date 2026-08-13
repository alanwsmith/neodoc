use anyhow::Result;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_basic_shorthand_tests(
  config: &NeoConfig
) -> Result<()> {
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates/shorthands/basic");
  dbg!(template_root);
  Ok(())
}
