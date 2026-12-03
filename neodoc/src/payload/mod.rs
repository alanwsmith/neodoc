use crate::neo_error::NeoError;
use serde::{Deserialize, Serialize};
// use serde_json::Value;
use crate::parsers::container::Container;

#[derive(Debug, Deserialize, Serialize)]
pub struct Payload {
  pub key: String,
  pub input: Container,
  pub output: Option<Result<String, NeoError>>,
}
