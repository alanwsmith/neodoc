pub mod config;
pub mod shorthand;
pub mod shorthand_list;
pub mod shorthand_token;
pub mod token_list;
use std::path::PathBuf;

use crate::neo_config::shorthand::Shorthand;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct NeoConfig {
  pub working_root: Option<PathBuf>,
  pub shorthands: Vec<Shorthand>,
}
