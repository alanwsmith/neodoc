pub mod metadata;
pub mod shorthand_auto;
pub mod text_auto;

use crate::parsers::content::metadata::ContentMetadata;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Content {
  #[allow(non_snake_case)]
  Span {
    category: String,
    container: String,
    attrs: Vec<ContentMetadata>,
    payload: Vec<Content>,
    flags: Vec<ContentMetadata>,
    subCategory: String,
    template: String,
  },
  #[allow(non_snake_case)]
  Shorthand {
    category: String,
    container: String,
    attrs: Vec<ContentMetadata>,
    payload: Vec<Content>,
    flags: Vec<ContentMetadata>,
    subCategory: String,
    template: String,
  },
  #[allow(non_snake_case)]
  Text {
    container: String,
    payload: String,
    subCategory: String,
    template: String,
    category: String,
  },
}
