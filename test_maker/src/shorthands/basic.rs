use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_basic_shorthand_tests(
  config: &NeoConfig
) -> Result<()> {
  let key = "basic";
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates/shorthands")
    .join(key);
  let env = get_env()?;
  for shorthand in config.default_shorthands().iter() {
    for template_key in config.template_list(&template_root) {
      let template_id =
        format!("shorthands/{}/{}", key, template_key.display());
      let template = env.get_template(&template_id).unwrap();
      let content =
        template.render(context!(shorthand, shorthand)).unwrap();
      let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(config.working_root.as_ref().unwrap())
        .join("shorthand")
        .join(&shorthand.key)
        .join(&template_key);
      write_file_with_mkdir(&path, &content)?;
    }
  }
  Ok(())
}
