use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn deploy_block(config: &NeoConfig) -> Result<()> {
  err_tests(config)?;
  ok_tests(config)?;
  Ok(())
}

pub fn err_tests(config: &NeoConfig) -> Result<()> {
  let input_base = "block/ok";
  let output_base = "block/ok";
  let env = get_env()?;
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates")
    .join(input_base);
  for template_key in config.template_list(&template_root) {
    let template_id =
      format!("{}/{}", input_base, template_key.display());
    let template = env.get_template(&template_id).unwrap();
    let content = template.render(context!()).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../website/content/tests/fixtures_auto/")
      .join(output_base)
      .join(&template_key);
    write_file_with_mkdir(&path, &content)?;
  }
  Ok(())
}
pub fn ok_tests(config: &NeoConfig) -> Result<()> {
  let input_base = "block/ok";
  let output_base = "block/ok";
  let env = get_env()?;
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates")
    .join(input_base);
  for template_key in config.template_list(&template_root) {
    let template_id =
      format!("{}/{}", input_base, template_key.display());
    let template = env.get_template(&template_id).unwrap();
    let content = template.render(context!()).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../website/content/tests/fixtures_auto/")
      .join(output_base)
      .join(&template_key);
    write_file_with_mkdir(&path, &content)?;
  }
  Ok(())
}
