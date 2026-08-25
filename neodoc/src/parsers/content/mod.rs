use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Content {
  // REMINDER: Order is important
  // here based on the way the
  // deserialization happens.
  // If Flag gets moved about
  // the others, it slurps
  // up everything
  Span {
    r#type: String,
    container: String,
    attrs: Vec<Content>,
    payload: Vec<Content>,
    flags: Vec<Content>,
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
  Attr {
    key: String,
    payload: Vec<Content>,
  },
  Flag {
    payload: Vec<Content>,
  },
}
