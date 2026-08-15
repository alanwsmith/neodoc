use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_text_shorthand_character_tests(
  config: &NeoConfig
) -> Result<()> {
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates/text_shorthand_character");
  let env = get_env()?;
  for token in config.all_shorthand_tokens().iter() {
    for template_key in config.template_list(&template_root) {
      let template_id = format!(
        "text_shorthand_character/{}",
        template_key.display()
      );
      let template = env.get_template(&template_id).unwrap();
      let content = template.render(context!(token)).unwrap();
      println!("{}", &content);
    }
  }
  Ok(())
}
