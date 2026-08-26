use crate::parsers::content::Content;
use minijinja::State;
use minijinja::context;
use minijinja::{Error, Value};
use serde::Deserialize;

pub fn text(
  state: &State,
  input: Value,
) -> Result<Value, Error> {
  dbg!(&input);
  if let Ok(data) = Content::deserialize(&input) {
    let text = match data.clone() {
      Content::Attr { payload, .. } => {
        let out = payload
          .iter()
          .map(|item| {
            text(state, Value::from_serialize(item))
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
            text(state, Value::from_serialize(item))
              .unwrap()
              .to_string()
          })
          .collect::<Vec<_>>()
          .join("");
        out.to_string()
      }
      Content::Span {
        attrs,
        container,
        payload,
        flags,
        subtype,
        template,
        r#type,
      } => {
        let template_key = format!(
          "{}/{}/{}/{}",
          container, r#type, subtype, template
        );

        match state.get_template(&template_key) {
          Ok(template) => {
            match template.render(context!(current => payload)) {
              Ok(content) => content.to_string(),
              Err(e) => e.to_string(),
            }
          }
          Err(e) => e.to_string(),
        };

        dbg!(&payload);
        "xxxx".to_string()

        //let out = payload
        //  .iter()
        //  .map(|item| {
        //    //text(state, Value::from_serialize(item))
        //     // .unwrap()
        //      //.to_string()
        //  })
        //  .collect::<Vec<_>>()
        //  .join("");
        //out.to_string()
      }
      Content::Text {
        container,
        payload,
        subtype,
        template,
        r#type,
      } => {
        let template_key = format!(
          "{}/{}/{}/{}",
          container, r#type, subtype, template
        );
        match state.get_template(&template_key) {
          Ok(template) => {
            match template.render(context!(current => payload)) {
              Ok(content) => content.to_string(),
              Err(e) => e.to_string(),
            }
          }
          Err(e) => e.to_string(),
        }
      }
    };
    return Ok(Value::from_safe_string(text));
  }
  Ok(Value::from_safe_string(input.to_string()))
}
