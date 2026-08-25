use crate::parsers::content::Content;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Metadata {
  Attr { key: String, payload: Vec<Content> },
  Flag { payload: Vec<Content> },
}
