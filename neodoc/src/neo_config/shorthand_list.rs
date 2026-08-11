use crate::neo_config::NeoConfig;
use anyhow::Result;

impl NeoConfig {
  pub fn shorthand_list(&self) -> Vec<String> {
    self
      .shorthands
      .iter()
      .map(|sh| sh.key.to_string())
      .collect()
  }
}
