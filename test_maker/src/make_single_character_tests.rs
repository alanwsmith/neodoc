use crate::get_env::get_env;
use anyhow::Result;
use minijinja::context;
use neodoc::neo_config::NeoConfig;
use std::fs;

pub fn make_single_character_tests(
  config: &NeoConfig
) -> Result<()> {
  let env = get_env()?;
  let template = env.get_template("single_character.json").unwrap();

  for shorthand in config.shorthand_list().iter() {
    for token in config.token_list().iter() {
      let output = template
      .render(context!(name => token.name, character=> token.character ))
      .unwrap();
      let path = config.test_root.as_ref().unwrap().join(format!(
        "{}_shorthand/generated/single_{}.json",
        shorthand, token.name
      ));
      println!("Making: {}", &path.display());
      fs::write(path, output)?;
    }
  }
  Ok(())
}
