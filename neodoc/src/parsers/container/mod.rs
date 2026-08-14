pub mod metadata;

use crate::parsers::container::metadata::ContainerMetadata;
use crate::parsers::section::bound::SectionBound;
use serde::{Deserialize, Serialize};

#[allow(non_snake_case)]
#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Container {
  Section {
    attrs: Vec<ContainerMetadata>,
    bound: SectionBound,
    content: Vec<Container>,
    flags: Vec<ContainerMetadata>,
    r#type: String,
    subType: String,
    template: String,
  },
  Wrapper,
  Block,
}
