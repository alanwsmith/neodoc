pub mod config;
pub mod shorthand;
pub mod shorthand_token;
pub mod utils;

use crate::shorthand::Shorthand;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NeoConfig {
  pub shorthands: Vec<Shorthand>,
  pub special_characters: BTreeMap<String, String>,
}
