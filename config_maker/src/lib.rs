pub mod config;
pub mod extra_character;
pub mod shorthand;
pub mod utils;
// pub mod shorthand_list;
// pub mod shorthand_lists;
// pub mod shorthand_token;
// pub mod template_list;
// pub mod token_list;
//pub mod tokens_for_shorthand;

use crate::extra_character::ExtraCharacter;
use crate::shorthand::Shorthand;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NeoConfig {
  pub backslash_character: ExtraCharacter,
  pub extra_characters: Vec<ExtraCharacter>,
  pub shorthands: Vec<Shorthand>,
  pub working_root: Option<PathBuf>,
}
