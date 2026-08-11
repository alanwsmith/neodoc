pub mod config;
pub mod shorthand;
pub mod shorthand_token;

use crate::neo_config::shorthand::Shorthand;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct NeoConfig {
  pub shorthands: Vec<Shorthand>,
}

impl Default for NeoConfig {
  fn default() -> Self {
    Self::new()
  }
}
