use minijinja::{Error, Value};
use serde::Deserialize;

use crate::parsers::content::Content;

pub fn content(input: Value) -> Result<Value, Error> {
  let data = Content::deserialize(&input)?;
  let text = match data {
    Content::Span { payload, .. } => payload
      .iter()
      .map(|p| {
        content(Value::from_serialize(p)).unwrap().to_string()
      })
      .collect::<Vec<_>>()
      .join(""),
    Content::Text { payload, .. } => payload.to_string(),
    Content::RenderArray(array) => array
      .iter()
      .map(|item| {
        content(Value::from_serialize(item)).unwrap().to_string()
      })
      .collect::<Vec<_>>()
      .join(""),
  };
  Ok(Value::from_safe_string(text))
}
