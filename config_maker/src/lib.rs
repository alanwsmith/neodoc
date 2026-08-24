pub mod config;
pub mod shorthand;
pub mod shorthand_token;
pub mod special_character;
pub mod utils;
// pub mod shorthand_list;
// pub mod shorthand_lists;
// pub mod template_list;
// pub mod token_list;
//pub mod tokens_for_shorthand;

use std::collections::BTreeMap;

use crate::shorthand::Shorthand;
// use crate::special_character::SpecialCharacter;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NeoConfig {
  pub shorthands: Vec<Shorthand>,
  pub special_characters: BTreeMap<String, String>,
}
