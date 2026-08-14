pub mod metadata;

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
    content: Vec<Content>,
    flags: Vec<ContentMetadata>,
    subCategory: String,
    template: String,
  },
  #[allow(non_snake_case)]
  Shorthand {
    category: String,
    container: String,
    attrs: Vec<ContentMetadata>,
    content: Vec<Content>,
    flags: Vec<ContentMetadata>,
    subCategory: String,
    template: String,
  },
  #[allow(non_snake_case)]
  Text {
    container: String,
    content: String,
    subCategory: String,
    template: String,
    category: String,
  },
}
