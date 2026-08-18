use crate::{NeoConfig, shorthand::Shorthand};

// Return the collection of basic shorthands
impl NeoConfig {
  pub fn basic_shorthands(&self) -> Vec<Shorthand> {
    let included = [
      "emphasis",
      "footnote_link",
      "footnote_return",
      "mark",
      "strike",
      "strong",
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
