pub mod utils;

use crate::neo_error::NeoError;
use crate::state::State;
use minijinja::context;
use utils::get_env::get_env;

pub fn render(input: &str) -> State {
  // TODO: Update this to accept JSON5
  let mut state = serde_json::from_str::<State>(input).unwrap();
  match get_env() {
    Ok(env) => {
      for payload in state.payloads.iter_mut() {
        let template_key = format!(
          "{}/{}/{}/{}",
          payload.input.get("container").unwrap().as_str().unwrap(),
          payload.input.get("type").unwrap().as_str().unwrap(),
          payload.input.get("subType").unwrap().as_str().unwrap(),
          payload.input.get("template").unwrap().as_str().unwrap(),
        );
        if let Ok(template) = env.get_template(&template_key)
          && let Ok(content) =
            template.render(context!(payload => payload.input))
        {
          payload.output = Some(Ok(content));
        }
      }
    }
    Err(_e) => {
      // TODO: Improve this messaging
      return State::panic(NeoError::Unknown);
    }
  }
  state

  // let mut state: State = serde_json::from_str(input)?;
  // let env = get_env()?;
  // for payload in state.payloads.iter_mut() {
  //   let template_key = format!(
  //     "{}/{}/{}/{}",
  //     payload.input.get("container").unwrap().as_str().unwrap(),
  //     payload.input.get("type").unwrap().as_str().unwrap(),
  //     payload.input.get("subType").unwrap().as_str().unwrap(),
  //     payload.input.get("template").unwrap().as_str().unwrap(),
  //   );
  //   let template = env.get_template(&template_key).unwrap();
  //   let content = template.render(context!()).unwrap();
  //   // payload.output = Some(Ok(content));
  // }

  // Ok(
  //   serde_json::
  //   state)
}
