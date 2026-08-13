use crate::get_env::get_env;
use neodoc_config_maker::NeoConfig;
use anyhow::Result;
use minijinja::context;
use std::fs;

pub fn make_shorthand_mod_files(config: &NeoConfig) -> Result<()> {
  let env = get_env()?;
  let template = env.get_template("shorthands/mod.rs").unwrap();
  for shorthand in config.default_shorthands().iter() {
    let shorthand_dir =
      config.working_root.as_ref().unwrap().join(shorthand);
    let path = shorthand_dir.join("mod.rs");
    fs::create_dir_all(&shorthand_dir)?;
    let output = template
      .render(context!(
        shorthand // tokens => config.extra_characters
      ))
      .unwrap();
    fs::write(path, output)?;
  }
  Ok(())
}
