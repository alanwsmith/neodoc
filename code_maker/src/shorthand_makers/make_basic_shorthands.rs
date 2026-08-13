use anyhow::Result;
use neodoc::neo_config::NeoConfig;

pub fn make_basic_shorthands(config: &NeoConfig) -> Result<()> {
  dbg!(config.default_shorthands());
  Ok(())
}
