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
    .join("templates/shorthand")
    .join(key);
  let env = get_env()?;
  for shorthand in config.basic_shorthands().iter() {
    for template_key in config.template_list(&template_root) {
      let template_id =
        format!("shorthand/{}/{}", key, template_key.display());
      let template = env.get_template(&template_id).unwrap();
      let content = template.render(context!(shorthand)).unwrap();
      let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../website/content/tests/fixtures_auto/shorthand")
        .join(&shorthand.key)
        .join(&template_key);
      // dbg!(&path);
      write_file_with_mkdir(&path, &content)?;
    }
  }
  Ok(())
}
