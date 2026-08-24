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
  pub kind: ShorthandKind,
  pub tokens: (String, String, String, String), // TODO: Move html_tag under ShorthandKind::Default
                                                //  pub html_tag: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ShorthandKind {
  Default { html_tag: String },
  Code { html_tag: String },
  Named,
  TODO,
}

impl Shorthand {
  pub fn new_default(
    key: &str,
    open_token: &str,
    open_name: &str,
    close_token: &str,
    close_name: &str,
    html_tag: &str,
    tokens: (&str, &str, &str, &str),
  ) -> Shorthand {
    Shorthand {
      key: key.to_string(),
      open_token: open_token.to_string(),
      open_name: open_name.to_string(),
      open_tag: format!("{}{}", open_token, open_token),
      close_token: close_token.to_string(),
      close_name: close_name.to_string(),
      close_tag: format!("{}{}", close_token, close_token),
      //     html_tag: Some(html_tag.to_string()),
      kind: ShorthandKind::Default {
        html_tag: html_tag.to_string(),
      },
      tokens: (
        tokens.0.to_string(),
        tokens.1.to_string(),
        tokens.2.to_string(),
        tokens.3.to_string(),
      ),
    }
  }

  pub fn new_code(
    key: &str,
    open_token: &str,
    open_name: &str,
    close_token: &str,
    close_name: &str,
    html_tag: &str,
    tokens: (&str, &str, &str, &str),
  ) -> Shorthand {
    Shorthand {
      key: key.to_string(),
      open_token: open_token.to_string(),
      open_name: open_name.to_string(),
      open_tag: format!("{}{}", open_token, open_token),
      close_token: close_token.to_string(),
      close_name: close_name.to_string(),
      close_tag: format!("{}{}", close_token, close_token),
      kind: ShorthandKind::Code {
        html_tag: html_tag.to_string(),
      },
      tokens: (
        tokens.0.to_string(),
        tokens.1.to_string(),
        tokens.2.to_string(),
        tokens.3.to_string(),
      ),
    }
  }

  pub fn new_named_span(
    key: &str,
    open_token: &str,
    open_name: &str,
    close_token: &str,
    close_name: &str,
    tokens: (&str, &str, &str, &str),
  ) -> Shorthand {
    Shorthand {
      key: key.to_string(),
      open_token: open_token.to_string(),
      open_name: open_name.to_string(),
      open_tag: format!("{}{}", open_token, open_token),
      close_token: close_token.to_string(),
      close_name: close_name.to_string(),
      close_tag: format!("{}{}", close_token, close_token),
      kind: ShorthandKind::Named,
      tokens: (
        tokens.0.to_string(),
        tokens.1.to_string(),
        tokens.2.to_string(),
        tokens.3.to_string(),
      ),
    }
  }

  // pub fn new(
  //   key: &str,
  //   open_token: &str,
  //   open_name: &str,
  //   close_token: &str,
  //   close_name: &str,
  //   html_tag: Option<&str>,
  // ) -> Shorthand {
  //   Shorthand {
  //     key: key.to_string(),
  //     open_token: open_token.to_string(),
  //     open_name: open_name.to_string(),
  //     open_tag: format!("{}{}", open_token, open_token),
  //     close_token: close_token.to_string(),
  //     close_name: close_name.to_string(),
  //     close_tag: format!("{}{}", close_token, close_token),
  //     html_tag: html_tag.map(|t| t.to_string()),
  //     kind: ShorthandKind::TODO,
  //   }
  // }

  //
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
