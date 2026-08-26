#![allow(warnings)]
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
  if let Ok(values) = input.try_iter() {
    return Ok(Value::from_safe_string(
      values
        .into_iter()
        .filter_map(|item| {
          if let Ok(data) = Content::deserialize(&item) {
            match data {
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
                    match template
                      .render(context!(current => &item))
                    {
                      Ok(content) => Some(content.to_string()),
                      Err(e) => Some(e.to_string()),
                    }
                  }
                  Err(e) => Some(e.to_string()),
                }
              }
              Content::Attr { .. } => None,
              Content::Span {
                r#type,
                container,
                attrs,
                payload,
                flags,
                subtype,
                template,
              } => {
                let template_key = format!(
                  "{}/{}/{}/{}",
                  container, r#type, subtype, template
                );
                match state.get_template(&template_key) {
                  Ok(template) => {
                    match template
                      .render(context!(current => &item))
                    {
                      Ok(content) => Some(content.to_string()),
                      Err(e) => Some(e.to_string()),
                    }
                  }
                  Err(e) => Some(e.to_string()),
                }
              }
              Content::Flag { .. } => None,
            }
          } else {
            None
          }
        })
        .collect::<Vec<_>>()
        .join(""),
    ));
  };

  //if let Ok(data) = Content::deserialize(&input) {
  //  let text = match data.clone() {
  //    Content::Attr { payload, .. } => {
  //      let out = payload
  //        .iter()
  //        .map(|item| {
  //          text(state, Value::from_serialize(item))
  //            .unwrap()
  //            .to_string()
  //        })
  //        .collect::<Vec<_>>()
  //        .join("");
  //      out.to_string()
  //    }
  //    Content::Flag { payload } => {
  //      let out = payload
  //        .iter()
  //        .map(|item| {
  //          text(state, Value::from_serialize(item))
  //            .unwrap()
  //            .to_string()
  //        })
  //        .collect::<Vec<_>>()
  //        .join("");
  //      out.to_string()
  //    }
  //    Content::Span {
  //      attrs,
  //      container,
  //      payload,
  //      flags,
  //      subtype,
  //      template,
  //      r#type,
  //    } => {
  //      //      "ccccc".to_string()
  //      // let template_key = format!(
  //      //   "{}/{}/{}/{}",
  //      //   container, r#type, subtype, template
  //      // );
  //      // match state.get_template(&template_key) {
  //      //   Ok(template) => {
  //      //     match template.render(context!(current => payload)) {
  //      //       Ok(content) => content.to_string(),
  //      //       Err(e) => e.to_string(),
  //      //     }
  //      //   }
  //      //   Err(e) => e.to_string(),
  //      // }
  //      //       dbg!(&payload);
  //      //        "xxxx".to_string()
  //      let out = payload
  //        .iter()
  //        .map(|item| {
  //          match item {
  //            Content::Span {
  //              r#type,
  //              container,
  //              attrs,
  //              payload,
  //              flags,
  //              subtype,
  //              template,
  //            } => {
  //              dbg!(&payload);
  //              let template_key = format!(
  //                "{}/{}/{}/{}",
  //                container, r#type, subtype, template
  //              );
  //              match state.get_template(&template_key) {
  //                Ok(template) => {
  //                  match template.render(context!(current => item))
  //                  {
  //                    Ok(content) => content.to_string(),
  //                    Err(e) => e.to_string(),
  //                  }
  //                }
  //                Err(e) => e.to_string(),
  //              }
  //              //"xxx".to_string()
  //            }
  //            Content::Attr { key, payload } => {
  //              "TODO_OUTPUT_ATTR".to_string()
  //            }
  //            Content::Flag { payload } => {
  //              "TODO_OUTPUT_FLAG".to_string()
  //            }
  //            Content::Text {
  //              container,
  //              payload,
  //              subtype,
  //              template,
  //              r#type,
  //            } => "TODO_OUTPUT_TEXT".to_string(),
  //          }
  //          // let template_key = format!(
  //          //   "{}/{}/{}/{}",
  //          //   item.container,
  //          //   item.r#type,
  //          //   item.subtype,
  //          //   item.template
  //          // );
  //          // match state.get_template(&template_key) {
  //          //   Ok(template) => {
  //          //     match template.render(context!(current => payload))
  //          //     {
  //          //       Ok(content) => content.to_string(),
  //          //       Err(e) => e.to_string(),
  //          //     }
  //          //   }
  //          //   Err(e) => e.to_string(),
  //          // };
  //          // "xxxx".to_string()
  //          // text(state, Value::from_serialize(item))
  //          //   .unwrap()
  //          //.to_string()
  //        })
  //        .collect::<Vec<_>>()
  //        .join("");
  //      out.to_string()
  //      //
  //    }
  //    Content::Text {
  //      container,
  //      payload,
  //      subtype,
  //      template,
  //      r#type,
  //    } => {
  //      let template_key = format!(
  //        "{}/{}/{}/{}",
  //        container, r#type, subtype, template
  //      );
  //      match state.get_template(&template_key) {
  //        Ok(template) => {
  //          match template.render(context!(current => payload)) {
  //            Ok(content) => content.to_string(),
  //            Err(e) => e.to_string(),
  //          }
  //        }
  //        Err(e) => e.to_string(),
  //      }
  //    }
  //  };
  //  return Ok(Value::from_safe_string(text));
  //}

  Ok(Value::from_safe_string("ERROR_PROCESSING_TEXT".to_string()))
}
