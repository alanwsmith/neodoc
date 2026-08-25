use crate::parsers::metadata::Metadata;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Content {
  Span {
    r#type: String,
    container: String,
    attrs: Vec<Metadata>,
    payload: Vec<Content>,
    flags: Vec<Metadata>,
    subtype: String,
    template: String,
  },
  Text {
    container: String,
    payload: String,
    subtype: String,
    template: String,
    r#type: String,
  },
  //  RenderArray(Vec<Content>),
}
