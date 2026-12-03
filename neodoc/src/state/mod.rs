use crate::neo_error::NeoError;
use crate::payload::Payload;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct State {
  pub ok: Option<String>,
  pub err: Option<String>,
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

impl State {
  pub fn new(request_string: &str) -> Result<State> {
    let state: State = serde_json::from_str(request_string)?;
    Ok(state)
  }

  pub fn panic(_e: NeoError) -> State {
    // TODO: Improve this messaging
    State {
      err: Some("Error: Invalid state.".to_string()),
      payloads: vec![],
      ok: None,
    }
  }
}

/*
 * {
 *  "payloads": [
 *
 *      "key": "some_key",
 *      "input": "some_intput"
 *  ]
 * }
 */
