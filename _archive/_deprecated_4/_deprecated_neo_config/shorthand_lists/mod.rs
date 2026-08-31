use crate::neo_config::NeoConfig;

// REMINDER: This provides a list of the
// shorthands that all have the same basic
// functionality (e.g. not code and maybe
// others, tbd)
impl NeoConfig {
  pub fn default_shorthands(&self) -> Vec<String> {
    let skip_these = ["code", "custom", "html", "image", "link"];
    self
      .shorthands
      .iter()
      .filter(|sh| !skip_these.contains(&sh.key.as_str()))
      .map(|sh| sh.key.to_string())
      .collect()
  }
}
