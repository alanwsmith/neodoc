pub mod metadata;

use crate::parsers::container::metadata::Metadata;
use crate::parsers::content::Content;
use crate::parsers::section::bound::SectionBound;
use serde::{Deserialize, Serialize};

#[allow(non_snake_case)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Container {
  Sections {
    container: String,
    payload: Vec<Container>,
    subType: String,
    template: String,
    r#type: String,
  },
  Section {
    container: String,
    attrs: Vec<Metadata>,
    bound: SectionBound,
    flags: Vec<Metadata>,
    payload: Vec<Container>,
    subType: String,
    template: String,
    r#type: String,
  },
  Wrapper {
    container: String,
    payload: Vec<Container>,
    subType: String,
    template: String,
    r#type: String,
  },
  Block {
    container: String,
    payload: Vec<Content>,
    subType: String,
    template: String,
    r#type: String,
  },
  Content(Content),
}

/*

/CONTAINER/CATEGORY/SUBCATEGORY/TEMPLATE

/section/p/p/default
/section/p/my-thing/default

/wrapper/list/item/default
/wrapper/numbered/item/default
/wrapper/description/term/default
/wrapper/description/details/default

/block/content/basic/default
/block/raw/basic/default

/content/text/normal/default
/content/text/escaped/default
/content/shorthand/emphasis/default
/content/shorthand/code/default
/content/span/del/default
/content/span/ins/default

*/
