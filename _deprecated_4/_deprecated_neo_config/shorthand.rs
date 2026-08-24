use crate::neo_config::shorthand_token::ShorthandToken;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Shorthand {
  pub key: String,
  pub open_token: ShorthandToken,
  pub close_token: ShorthandToken,
  /// pub tag: Option<String>,
  pub tag: String,
}

impl Shorthand {
  pub fn new(
    key: &str,
    open_character: &str,
    open_name: &str,
    close_character: &str,
    close_name: &str,
    tag: Option<&str>,
  ) -> Shorthand {
    Shorthand {
      key: key.to_string(),
      open_token: ShorthandToken {
        name: open_name.to_string(),
        character: open_character.to_string(),
      },
      close_token: ShorthandToken {
        name: close_name.to_string(),
        character: close_character.to_string(),
      },
      tag: "asdf".to_string(),
    }
  }
}
