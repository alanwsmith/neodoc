// DEPRECATED: Delete next time you see this.
//
use crate::NeoConfig;
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct ShorthandToken {
  open_char: String,
  close_char: String,
  open_tag: String,
  close_tag: String,
}

// impl NeoConfig {
//   pub fn tokens_for_shorthand(
//     &self,
//     key: &str,
//   ) -> Result<ShorthandToken> {
//     for shorthand in self.shorthands.iter() {
//       if shorthand.key == key {
//         let st = ShorthandToken {
//           open_tag: format!("{}{}", shorthand.);
//         }
//         return Ok(
//         );
//       }
//     }
//     Err(anyhow!("Could not find shorthand"))
//   }
// }
