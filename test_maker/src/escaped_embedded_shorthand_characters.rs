use crate::get_env::get_env;
use anyhow::Result;
use minijinja::context;
use neodoc::neo_config::NeoConfig;
use std::fs;

pub fn escaped_embedded_shorthand_characters(
  config: &NeoConfig
) -> Result<()> {
  let env = get_env()?;
  let template = env
    .get_template("escaped_embedded_shorthand_character.json")
    .unwrap();
  for shorthand in config.shorthand_list().iter() {
    let wrapper_tokens =
      config.tokens_for_shorthand(shorthand).unwrap();
    let start_token =
      format!("{}{}", wrapper_tokens.0, wrapper_tokens.0);
    let end_token =
      format!("{}{}", wrapper_tokens.1, wrapper_tokens.1);
    for token in config.token_list().iter() {
      // Don't output if it's the same section type
      // since that will always fail without
      // an escape.
      if token.character != wrapper_tokens.0
        && token.character != wrapper_tokens.1
      {
        let output = template
          .render(context!(
            character=> token.character,
            name => token.name,
            start_token,
            end_token,
            shorthand,
          ))
          .unwrap();
        let path =
          config.working_root.as_ref().unwrap().join(format!(
            "{}_shorthand/generated/escaped_embedded_shorthand_character_{}.json",
            shorthand, token.name
          ));
        // dbg!(&path);

        println!("Making: {}", &path.display());
        fs::write(path, output)?;
      }
    }
  }
  Ok(())
}
