#![allow(unused)]
pub mod block;
pub mod bound;
pub mod content;
pub mod content_parts;
pub mod metadata;
pub mod payload;
pub mod report;
pub mod section;
pub mod shorthand;

use nom_locate::LocatedSpan;
use serde::Deserialize;
use std::collections::BTreeMap;

#[allow(dead_code)]
const SINGLE_CHARACTERS: [u8; 23] = *b"`~!@#$%^&*(){}[]<>:|_-=";

pub type Input<'a> = LocatedSpan<&'a str, Vec<&'a str>>;

#[derive(Debug, Deserialize)]
pub struct NeoConfig {
  pub shorthands: BTreeMap<String, Shorthand>,
}

impl Default for NeoConfig {
  fn default() -> Self {
    Self::new()
  }
}

#[allow(unused)]
#[derive(Debug, Deserialize)]
pub struct Shorthand {
  pub open_token: ShorthandToken,
  pub close_token: ShorthandToken,
}

impl Shorthand {
  pub fn new(
    open_character: &str,
    open_name: &str,
    close_character: &str,
    close_name: &str,
  ) -> Shorthand {
    Shorthand {
      open_token: ShorthandToken {
        name: open_name.to_string(),
        character: open_character.to_string(),
      },
      close_token: ShorthandToken {
        name: close_name.to_string(),
        character: close_character.to_string(),
      },
    }
  }
}

#[derive(Debug, Deserialize)]
pub struct ShorthandToken {
  name: String,
  character: String,
}

impl NeoConfig {
  pub fn new() -> NeoConfig {
    let mut shorthands = BTreeMap::new();
    shorthands.insert(
      "code".to_string(),
      Shorthand::new("`", "backtick", "`", "backtick"),
    );
    shorthands.insert(
      "custom".to_string(),
      Shorthand::new("<", "less_than", ">", "greater_than"),
    );
    shorthands.insert(
      "emphasis".to_string(),
      Shorthand::new("_", "underscore", "_", "underscore"),
    );
    shorthands.insert(
      "footnote".to_string(),
      Shorthand::new("^", "caret", "^", "caret"),
    );
    shorthands.insert(
      "highlight".to_string(),
      Shorthand::new("!", "plus_sign", "!", "plus_sign"),
    );
    shorthands.insert(
      "html".to_string(),
      Shorthand::new("(", "plus_sign", ")", "plus_sign"),
    );
    shorthands.insert(
      "image".to_string(),
      Shorthand::new("+", "plus_sign", "+", "plus_sign"),
    );
    shorthands.insert(
      "link".to_string(),
      Shorthand::new(">", "greater_than", ">", "greater_than"),
    );
    shorthands.insert(
      "strong".to_string(),
      Shorthand::new("*", "asterisk", "*", "asterisk"),
    );
    shorthands.insert(
      "strike".to_string(),
      Shorthand::new("~", "tilde", "~", "tilde"),
    );
    NeoConfig { shorthands }
  }
}
