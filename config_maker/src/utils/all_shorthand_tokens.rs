#![allow(warnings)]
use crate::{NeoConfig, shorthand_token::ShorthandToken};
use std::collections::BTreeSet;

// Returns a deduped list of the of the
// tokens used across all the shorthands.
impl NeoConfig {
  pub fn all_shorthand_tokens(&self) -> BTreeSet<ShorthandToken> {
    let mut set = BTreeSet::new();
    for shorthand in self.shorthands.iter() {
      for token in shorthand.tokens.iter() {
        let name = self.special_characters.get(token).unwrap();
        set.insert(ShorthandToken {
          name: name.to_string(),
          character: token.to_string(),
        });
      }
      // set.insert(ShorthandToken {
      //   name: shorthand.open_name.clone(),
      //   character: shorthand.open_token.clone(),
      // });
      // set.insert(ShorthandToken {
      //   name: shorthand.close_name.clone(),
      //   character: shorthand.close_token.clone(),
      // });
    }
    set
  }
}
