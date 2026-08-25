use crate::parsers::content::Content;
use minijinja::{Error, Value};
use serde::Deserialize;

// TODO: escape HTML

pub fn safe_text(input: Value) -> Result<Value, Error> {
  let content = Content::deserialize(&input)?;
  let text = match content {
    Content::Span { payload, .. } => payload
      .iter()
      .map(|p| {
        safe_text(Value::from_serialize(p)).unwrap().to_string()
      })
      .collect::<Vec<_>>()
      .join(""),
    Content::Text { payload, .. } => payload.to_string(),
    Content::RenderArray(array) => array
      .iter()
      .map(|item| {
        safe_text(Value::from_serialize(item)).unwrap().to_string()
      })
      .collect::<Vec<_>>()
      .join(""),
  };
  Ok(Value::from_safe_string(text))
}
