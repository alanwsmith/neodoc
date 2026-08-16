use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize, Serialize)]
pub struct State {
  //   custom_templates: Option<Vec<HTMLTemplate>>,
  pub payloads: Vec<Payload>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Response {}

#[derive(Debug, Deserialize, Serialize)]
pub struct HTMLTemplate {
  pub path: String,
  pub content: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Payload {
  pub key: String,
  pub input: Value,
  pub output: Option<String>,
}

impl State {
  pub fn new(request_string: &str) -> Result<State> {
    let state: State = serde_json::from_str(request_string)?;
    Ok(state)
  }
}
