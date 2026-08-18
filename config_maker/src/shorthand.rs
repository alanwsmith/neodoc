use crate::NeoConfig;
// use crate::shorthand_token::ShorthandToken;
use anyhow::Result;
use anyhow::anyhow;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Shorthand {
  pub key: String,
  pub open_token: String,
  pub open_tag: String,
  pub open_name: String,
  pub close_token: String,
  pub close_tag: String,
  pub close_name: String,
  pub html_tag: Option<String>,
  pub html_attrs: Option<String>,
}

impl Shorthand {
  pub fn new(
    key: &str,
    open_token: &str,
    open_name: &str,
    close_token: &str,
    close_name: &str,
    html_tag: Option<&str>,
    html_attrs: Option<&str>,
  ) -> Shorthand {
    Shorthand {
      key: key.to_string(),
      open_token: open_token.to_string(),
      open_name: open_name.to_string(),
      open_tag: format!("{}{}", open_token, open_token),
      close_token: close_token.to_string(),
      close_name: close_name.to_string(),
      close_tag: format!("{}{}", close_token, close_token),
      html_tag: html_tag.map(|t| t.to_string()),
      html_attrs: html_attrs.map(|t| t.to_string()),
    }
  }
}

impl NeoConfig {
  pub fn shorthand(
    &self,
    key: &str,
  ) -> Result<Shorthand> {
    for shorthand in self.shorthands.iter() {
      if shorthand.key == key {
        return Ok(shorthand.clone());
      }
    }
    Err(anyhow!("Could not find shorthand"))
  }
}
