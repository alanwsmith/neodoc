use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ShorthandToken {
  pub name: String,
  pub character: String,
}

impl Ord for ShorthandToken {
  fn cmp(
    &self,
    other: &Self,
  ) -> Ordering {
    self.character.cmp(&other.character)
  }
}

impl PartialOrd for ShorthandToken {
  fn partial_cmp(
    &self,
    other: &Self,
  ) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl PartialEq for ShorthandToken {
  fn eq(
    &self,
    other: &Self,
  ) -> bool {
    self.character == other.character
  }
}
impl Eq for ShorthandToken {}
