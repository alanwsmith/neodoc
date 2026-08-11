pub mod config;
pub mod shorthand;
pub mod shorthand_list;
pub mod shorthand_token;
pub mod token_list;

use crate::neo_config::shorthand::Shorthand;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NeoConfig {
  pub working_root: Option<PathBuf>,
  pub shorthands: Vec<Shorthand>,
}
