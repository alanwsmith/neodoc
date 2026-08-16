pub mod utils;

use crate::state::State;
use anyhow::Result;
use utils::get_env::get_env;

pub fn render(input: &str) -> Result<State> {
  let mut state: State = serde_json::from_str(input)?;
  let _env = get_env()?;
  for payload in state.payloads.iter_mut() {
    let _template_key = format!(
      "{}/{}/{}/{}.neoj",
      payload.input.get("container").unwrap(),
      payload.input.get("category").unwrap(),
      payload.input.get("subCategory").unwrap(),
      payload.input.get("template").unwrap(),
    );
    // dbg!(&template_key);
    // dbg!(&payload);
  }
  Ok(state)
}
