use anyhow::Result;
use serde_json::Value;

pub fn render_ast(_state: Value) -> Result<Value> {
  let result = serde_json::from_str("{}")?;
  Ok(result)
}
