use crate::parsers::content::Content;
use minijinja::State;
// use minijinja::context;
use minijinja::{Error, Value};
use serde::Deserialize;

// TODO: Needs testing and output recursion
// (probably)

pub fn plain_text(
  state: &State,
  input: Value,
) -> Result<Value, Error> {
  let content = Content::deserialize(&input)?;
  let text = match content {
    Content::Attr { payload, .. } => {
      let out = payload
        .iter()
        .map(|item| {
          plain_text(state, Value::from_serialize(item))
            .unwrap()
            .to_string()
        })
        .collect::<Vec<_>>()
        .join("");
      out.to_string()
    }
    Content::Flag { payload } => {
      let out = payload
        .iter()
        .map(|item| {
          plain_text(state, Value::from_serialize(item))
            .unwrap()
            .to_string()
        })
        .collect::<Vec<_>>()
        .join("");
      out.to_string()
    }
    Content::Span { payload, .. } => payload
      .iter()
      .map(|p| {
        plain_text(state, Value::from_serialize(p))
          .unwrap()
          .to_string()
      })
      .collect::<Vec<_>>()
      .join(""),
    Content::Text { payload, .. } => payload.to_string(),
  };
  Ok(Value::from_safe_string(text))
}
