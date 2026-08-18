pub mod metadata;

use crate::parsers::content::metadata::ContentMetadata;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Content {
  #[allow(non_snake_case)]
  Span {
    r#type: String,
    container: String,
    attrs: Vec<ContentMetadata>,
    payload: Vec<Content>,
    flags: Vec<ContentMetadata>,
    subType: String,
    template: String,
  },
  #[allow(non_snake_case)]
  Shorthand {
    r#type: String,
    container: String,
    attrs: Vec<ContentMetadata>,
    payload: Vec<Content>,
    flags: Vec<ContentMetadata>,
    subType: String,
    template: String,
  },
  #[allow(non_snake_case)]
  Text {
    container: String,
    payload: String,
    subType: String,
    template: String,
    r#type: String,
  },
}
