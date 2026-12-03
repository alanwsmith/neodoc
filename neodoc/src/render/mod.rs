pub mod filters;
pub mod functions;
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
        // let template_key = format!(
        //   "{}/{}/{}/{}",
        //   payload.input.get("container").unwrap().as_str().unwrap(),
        //   payload.input.get("type").unwrap().as_str().unwrap(),
        //   payload.input.get("subtype").unwrap().as_str().unwrap(),
        //   payload.input.get("template").unwrap().as_str().unwrap(),
        // );

          let template_key = "tmp_key".to_string();

          
        match env.get_template(&template_key) {
          Ok(template) => {
            match template
              .render(context!(current => payload.input))
            {
              Ok(content) => {
                payload.output = Some(Ok(content));
              }
              Err(e) => {
                // TODO: Improve this messaging
                dbg!(&e);
                return State::panic(NeoError::Unknown);
              }
            }
          }
          Err(e) => {
            // TODO: Improve this messaging
            dbg!(&e);
            return State::panic(NeoError::Unknown);
          }
        }
      }
    }
    Err(e) => {
      // TODO: Improve this messaging
      dbg!(&e);
      return State::panic(NeoError::Unknown);
    }
  }
  state
}
