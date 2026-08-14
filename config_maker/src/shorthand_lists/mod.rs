use crate::{NeoConfig, shorthand::Shorthand};
pub mod token_list;

// REMINDER: This provides a list of the
// shorthands that all have the same basic
// functionality (e.g. not code and maybe
// others, tbd)
impl NeoConfig {
  pub fn default_shorthands(&self) -> Vec<Shorthand> {
    let skip_these = ["code", "custom", "html", "image", "link"];
    self
      .shorthands
      .clone()
      .into_iter()
      .filter(|sh| !skip_these.contains(&sh.key.as_str()))
      .collect()
  }
}
