use crate::parsers::content::Content;
use minijinja::State;
use minijinja::context;
use minijinja::{Error, Value};
use serde::Deserialize;

pub fn text(
  state: &State,
  input: Value,
) -> Result<Value, Error> {
  let data = Content::deserialize(&input)?;

  let tmp = match data.clone() {
    Content::Span { payload, .. } => {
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

      // let template_key = format!(
      //   "{}/{}/{}/{}",
      //   container, r#type, subtype, template
      // );
      // match state.get_template(&template_key) {
      //   Ok(template) => {
      //     match template.render(context!(current => payload)) {
      //       Ok(content) => content.to_string(),
      //       Err(e) => e.to_string(),
      //     }
      //   }
      //   Err(e) => e.to_string(),
      // }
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

  Ok(Value::from_safe_string(tmp))
  //  dbg!(tmp);

  // let text = match data {
  //   Content::Span { payload, .. } => payload
  //     .iter()
  //     .map(|p| {
  //       text(state, Value::from_serialize(p)).unwrap().to_string()
  //     })
  //     .collect::<Vec<_>>()
  //     .join(""),
  //   Content::Text { payload, .. } => payload.to_string(),
  //   Content::RenderArray(array) => array
  //     .iter()
  //     .map(|item| {
  //       text(state, Value::from_serialize(item))
  //         .unwrap()
  //         .to_string()
  //     })
  //     .collect::<Vec<_>>()
  //     .join(""),
  // };
  // Ok(input)

  //  Ok(Value::from_safe_string(text))
}
