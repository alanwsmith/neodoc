use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Deserialize, Error, Serialize)]
pub enum NeoError {
  #[error("neojinja error")]
  NeoJinja(String),
  #[error("serde_json error: {0}")]
  SerdeJSON(String),
  #[error("unknown data store error")]
  Unknown,
}

impl From<serde_json::Error> for NeoError {
  fn from(e: serde_json::Error) -> Self {
    NeoError::SerdeJSON(e.to_string())
  }
}

impl From<minijinja::Error> for NeoError {
  fn from(e: minijinja::Error) -> Self {
    NeoError::SerdeJSON(e.to_string())
  }
}
