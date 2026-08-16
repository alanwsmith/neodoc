pub mod utils;

use crate::state::State;
use anyhow::Result;
use minijinja::context;
use utils::get_env::get_env;

pub fn render(input: &str) -> Result<State> {
  let mut state: State = serde_json::from_str(input)?;
  let env = get_env()?;
  for payload in state.payloads.iter_mut() {
    let template_key = format!(
      "{}/{}/{}/{}",
      payload.input.get("container").unwrap().as_str().unwrap(),
      payload.input.get("category").unwrap().as_str().unwrap(),
      payload.input.get("subCategory").unwrap().as_str().unwrap(),
      payload.input.get("template").unwrap().as_str().unwrap(),
    );

    let template = env.get_template(&template_key).unwrap();
    let content = template.render(context!()).unwrap();
    dbg!(content);
    // dbg!(&template_key);
    // dbg!(&payload);
  }
  Ok(state)
}
