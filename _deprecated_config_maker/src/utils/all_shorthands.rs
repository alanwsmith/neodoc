use crate::{NeoConfig, shorthand::Shorthand};

// Return the collection of all basic shorthands
impl NeoConfig {
  pub fn all_shorthands(&self) -> Vec<Shorthand> {
    self.shorthands.clone()
  }
}
