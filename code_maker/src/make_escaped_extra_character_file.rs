use crate::get_env::get_env;
use anyhow::Result;
use minijinja::context;
use neodoc::neo_config::NeoConfig;
use std::fs;

pub fn make_escaped_extra_character_file(
  config: &NeoConfig
) -> Result<()> {
  let file_name = "escaped_extra_character.rs";
  let env = get_env()?;
  let template = env.get_template(file_name).unwrap();
  let path = config.working_root.as_ref().unwrap().join(file_name);

  let output = template
    .render(context!(
      tokens => config.extra_characters
    ))
    .unwrap();
  println!("{}", output);
  // fs::write(path, output)?;
  Ok(())
}
