use crate::utils::get_env::get_env;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::fs;

pub fn multiple_words(config: &NeoConfig) -> Result<()> {
  let file_name = "multiple_words.json";
  let template_path = format!("shorthands/text/{}", file_name);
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
      "{}_shorthand_text/generated/{}",
      shorthand, file_name
    ));
    println!("Making: {}", &path.display());
    fs::write(path, output)?;
  }
  Ok(())
}
