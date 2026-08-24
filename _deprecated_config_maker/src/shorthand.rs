use crate::NeoConfig;
use anyhow::Result;
use anyhow::anyhow;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Shorthand {
  pub key: String,
  pub kind: ShorthandKind,
  pub tokens: Vec<String>,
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
    html_tag: &str,
    tokens: Vec<&str>,
  ) -> Shorthand {
    Shorthand {
      key: key.to_string(),
      kind: ShorthandKind::Default {
        html_tag: html_tag.to_string(),
      },
      tokens: tokens.iter().map(|t| t.to_string()).collect(),
    }
  }

  pub fn new_code_span(
    key: &str,
    html_tag: &str,
    tokens: Vec<&str>,
  ) -> Shorthand {
    Shorthand {
      key: key.to_string(),
      kind: ShorthandKind::Code {
        html_tag: html_tag.to_string(),
      },
      tokens: tokens.iter().map(|t| t.to_string()).collect(),
    }
  }

  pub fn new_named_span(
    key: &str,
    tokens: Vec<&str>,
  ) -> Shorthand {
    Shorthand {
      key: key.to_string(),
      kind: ShorthandKind::Named,
      tokens: tokens.iter().map(|t| t.to_string()).collect(),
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

// impl NeoConfig {
//   pub fn shorthand(
//     &self,
//     key: &str,
//   ) -> Result<Shorthand> {
//     for shorthand in self.shorthands.iter() {
//       if shorthand.key == key {
//         return Ok(shorthand.clone());
//       }
//     }
//     Err(anyhow!("Could not find shorthand"))
//   }
// }
