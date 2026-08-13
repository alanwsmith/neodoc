use crate::get_env::get_env;
use neodoc_config_maker::NeoConfig;
use anyhow::Result;
use minijinja::context;
use std::fs;

pub fn escaped_shorthand_characters(
  config: &NeoConfig
) -> Result<()> {
  let file_name = "escaped_shorthand_character.rs";
  let env = get_env()?;
  let template = env.get_template(file_name).unwrap();
  let path = config.working_root.as_ref().unwrap().join(file_name);
  let output = template
    .render(context!(
      tokens => config.token_list()
    ))
    .unwrap();
  fs::write(path, output)?;
  Ok(())
}
