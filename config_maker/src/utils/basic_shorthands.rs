use crate::{NeoConfig, shorthand::Shorthand};

// Return the collection of basic shorthands
impl NeoConfig {
  pub fn basic_shorthands(&self) -> Vec<Shorthand> {
    self.shorthands.clone()
  }
}
