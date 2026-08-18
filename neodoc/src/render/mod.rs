pub mod utils;

use crate::neo_error::NeoError;
use crate::state::State;
use minijinja::context;
use utils::get_env::get_env;

pub fn render(input: &str) -> State {
  // TODO: Update this to accept JSON5
  let mut state = serde_json::from_str::<State>(input).unwrap();
  dbg!("eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee");

  match get_env() {
    Ok(env) => {
      dbg!("ASDASD");
      for payload in state.payloads.iter_mut() {
        let template_key = format!(
          "{}/{}/{}/{}",
          payload.input.get("container").unwrap().as_str().unwrap(),
          payload.input.get("type").unwrap().as_str().unwrap(),
          payload.input.get("subType").unwrap().as_str().unwrap(),
          payload.input.get("template").unwrap().as_str().unwrap(),
        );
        dbg!(&template_key);
        match env.get_template(&template_key) {
          Ok(template) => {
            dbg!("HERE");
            match template.render(context!(item => payload.input)) {
              Ok(content) => {
                payload.output = Some(Ok(content));
              }
              Err(_) => {
                return State::panic(NeoError::Unknown);
              }
            }
          }
          Err(_) => {
            return State::panic(NeoError::Unknown);
          }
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
