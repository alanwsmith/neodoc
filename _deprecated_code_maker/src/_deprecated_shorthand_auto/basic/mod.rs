use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_basic_shorthands(config: &NeoConfig) -> Result<()> {
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/templates/shorthand_auto/basic");
  let env = get_env()?;
  for shorthand in config.basic_shorthands().iter() {
    for template_key in config.template_list(&template_root) {
      let template_id =
        format!("shorthand_auto/basic/{}", &template_key.display());
      let template = env.get_template(&template_id).unwrap();
      let content = template.render(context!(shorthand)).unwrap();
      let file_name = PathBuf::from(&template_key)
        .file_name()
        .unwrap()
        .to_owned();
      let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../neodoc/src/parsers/shorthand_auto")
        .join(&shorthand.key)
        .join(&file_name);
      write_file_with_mkdir(&path, &content)?;
    }
  }
  Ok(())
}
