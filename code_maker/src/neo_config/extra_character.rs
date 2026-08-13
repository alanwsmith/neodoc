use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ExtraCharacter {
  pub key: String,
  pub character: String,
}

impl ExtraCharacter {
  pub fn new(
    key: &str,
    character: &str,
  ) -> ExtraCharacter {
    ExtraCharacter {
      key: key.to_string(),
      character: character.to_string(),
    }
  }
}
