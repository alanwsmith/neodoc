use crate::get_env::get_env;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::fs;

pub fn escaped_backslash_characters(
  config: &NeoConfig
) -> Result<()> {
  let file_name = "escaped_backslash_character.rs";
  let env = get_env()?;
  let template = env.get_template(file_name).unwrap();
  let path = config.working_root.as_ref().unwrap().join(file_name);
  let output = template
    .render(context!(
      token => config.backslash_character
    ))
    .unwrap();
  fs::write(path, output)?;
  Ok(())
}
