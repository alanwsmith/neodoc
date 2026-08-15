use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_sections_tests(config: &NeoConfig) -> Result<()> {
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates/sections");
  let env = get_env()?;
  for template_key in config.template_list(&template_root) {
    let template_id =
      format!("sections/{}", template_key.display());
    let template = env.get_template(&template_id).unwrap();
    let content = template.render(context!()).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../website/content/tests/fixtures_auto/sections")
      .join(&template_key);
    // dbg!(&path);
    write_file_with_mkdir(&path, &content)?;
  }
  Ok(())
}
