use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SpecialCharacter {
  pub key: String,
  pub character: String,
}

impl SpecialCharacter {
  pub fn new(
    key: &str,
    character: &str,
  ) -> SpecialCharacter {
    SpecialCharacter {
      key: key.to_string(),
      character: character.to_string(),
    }
  }
}
