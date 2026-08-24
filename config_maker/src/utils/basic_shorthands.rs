use crate::{
  NeoConfig,
  shorthand::{Shorthand, ShorthandKind},
};

// Return the collection of basic shorthands
impl NeoConfig {
  pub fn basic_shorthands(&self) -> Vec<Shorthand> {
    self
      .shorthands
      .clone()
      .into_iter()
      .filter(|sh| matches!(sh.kind, ShorthandKind::Default { .. }))
      .collect()
  }
}
