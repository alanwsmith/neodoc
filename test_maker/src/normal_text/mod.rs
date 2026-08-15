use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_normal_text_ok_tests(config: &NeoConfig) -> Result<()> {
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates/normal_text/ok");
  let env = get_env()?;
  for template_key in config.template_list(&template_root) {
    let template_id =
      format!("normal_text/ok/{}", template_key.display());
    let template = env.get_template(&template_id).unwrap();
    let content = template.render(context!()).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../website/content/tests/fixtures_auto/normal_text/ok")
      .join(&template_key);
    write_file_with_mkdir(&path, &content)?;
  }
  Ok(())
}
