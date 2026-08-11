use crate::neo_config::{
  NeoConfig, shorthand::Shorthand, shorthand_token::ShorthandToken,
};
use anyhow::Result;
use std::collections::BTreeSet;

// Returns a deduped list of
impl NeoConfig {
  pub fn token_list(&self) -> Result<BTreeSet<ShorthandToken>> {
    let mut set = BTreeSet::new();
    for shorthand in self.shorthands.iter() {
      set.insert(shorthand.open_token.clone());
      set.insert(shorthand.close_token.clone());
    }
    Ok(set)
  }
}
