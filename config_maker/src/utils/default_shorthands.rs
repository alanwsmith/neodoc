use crate::{NeoConfig, shorthand::Shorthand};

impl NeoConfig {
  pub fn default_shorthands(&self) -> Vec<Shorthand> {
    let included = [
      "emphasis",
      "footnote",
      "footnote_return",
      "mark",
      "strong",
      "strile",
      "underline",
    ];
    self
      .shorthands
      .clone()
      .into_iter()
      .filter(|sh| included.contains(&sh.key.as_str()))
      .collect()
  }
}
