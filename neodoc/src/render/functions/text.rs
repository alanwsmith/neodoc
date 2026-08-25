use crate::parsers::content::Content;
use minijinja::{Error, Value};
use serde::Deserialize;

pub fn text(input: Value) -> Result<Value, Error> {
  let data = Content::deserialize(&input)?;
  let text = match data {
    Content::Span { payload, .. } => payload
      .iter()
      .map(|p| text(Value::from_serialize(p)).unwrap().to_string())
      .collect::<Vec<_>>()
      .join(""),
    Content::Text { payload, .. } => payload.to_string(),
    Content::RenderArray(array) => array
      .iter()
      .map(|item| {
        text(Value::from_serialize(item)).unwrap().to_string()
      })
      .collect::<Vec<_>>()
      .join(""),
  };
  Ok(Value::from_safe_string(text))
}
