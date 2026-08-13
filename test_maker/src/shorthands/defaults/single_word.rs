#![allow(unused)]
use crate::get_env::get_env;
use neodoc_config_maker::NeoConfig;
use anyhow::Result;
use minijinja::context;
use std::fs;

pub fn single_word(config: &NeoConfig) -> Result<()> {
  let env = get_env()?;
  let template =
    env.get_template("shorthands/single_word.json").unwrap();
  for shorthand in config.default_shorthands().iter() {
    let wrapper_tokens =
      config.tokens_for_shorthand(shorthand).unwrap();
    let start_token =
      format!("{}{}", wrapper_tokens.0, wrapper_tokens.0);
    let end_token =
      format!("{}{}", wrapper_tokens.1, wrapper_tokens.1);
    let output = template
      .render(context!(start_token, end_token, shorthand,))
      .unwrap();
    let path = config.working_root.as_ref().unwrap().join(format!(
      "{}_shorthand/generated/single_word.json",
      shorthand
    ));
    println!("Making: {}", &path.display());
    fs::write(path, output)?;
  }
  Ok(())
}
