use crate::utils::get_env::get_env;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::fs;

pub fn just_text(config: &NeoConfig) -> Result<()> {
  let type_key = "basic";
  let dir_key = "tag/ok";
  let file_key = "just_text.json";
  //
  let template_path =
    format!("{}/{}/{}", type_key, dir_key, file_key);
  //
  let env = get_env()?;
  let template = env.get_template(&template_path).unwrap();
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
      "{}_shorthand/{}/{}",
      shorthand, dir_key, file_key
    ));
    println!("Making: {}", &path.display());
    //   fs::write(path, output)?;
  }
  Ok(())
}
