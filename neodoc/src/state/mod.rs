use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Debug, Deserialize, Serialize)]
pub struct State {
  //   custom_templates: Option<Vec<HTMLTemplate>>,
  payloads: Vec<Payload>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Response {}

#[derive(Debug, Deserialize, Serialize)]
pub struct HTMLTemplate {
  path: String,
  content: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Payload {}

impl State {
  pub fn new(request_string: &str) -> Result<State> {
    let state: State = serde_json::from_str(request_string)?;
    Ok(state)
  }
}
