use crate::neo_config::NeoConfig;
use anyhow::{Result, anyhow};

impl NeoConfig {
  pub fn tokens_for_shorthand(
    &self,
    key: &str,
  ) -> Result<(String, String)> {
    for shorthand in self.shorthands.iter() {
      if shorthand.key == key {
        return Ok((
          shorthand.open_token.character.clone(),
          shorthand.close_token.character.clone(),
        ));
      }
    }
    Err(anyhow!("Could not find shorthand"))
  }
}
