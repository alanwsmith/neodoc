use crate::state::State;
use anyhow::Result;
use serde_json::Value;

pub fn render_ast(_state: State) -> Result<Value> {
  let result = serde_json::from_str("{}")?;
  Ok(result)
}
