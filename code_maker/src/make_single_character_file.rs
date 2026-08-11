use crate::get_env::get_env;
use anyhow::Result;
use minijinja::context;
use neodoc::neo_config::NeoConfig;
use std::fs;

pub fn make_single_character_file(
  config: &NeoConfig
) -> Result<()> {
  let env = get_env()?;
  let template = env.get_template("single_character.rs").unwrap();
  let path = config
    .working_root
    .as_ref()
    .unwrap()
    .join("single_character.rs");
  let output = template
    .render(context!(
      tokens => config.token_list()
    ))
    .unwrap();
  dbg!(&path);
  fs::write(path, output)?;
  Ok(())

  //
}
