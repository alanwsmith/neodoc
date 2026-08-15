use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn deploy_text(config: &NeoConfig) -> Result<()> {
  err_tests(config)?;
  ok_tests(config)?;
  single_shorthand_character(config)?;
  Ok(())
}

pub fn err_tests(config: &NeoConfig) -> Result<()> {
  let input_base = "text/err";
  let output_base = "text/err";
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
  let input_base = "text/ok";
  let output_base = "text/ok";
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

pub fn single_shorthand_character(
  config: &NeoConfig
) -> Result<()> {
  let input_base = "text/auto/shorthand-characters";
  let output_base = "text/auto";
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates")
    .join(input_base);
  let env = get_env()?;
  for template_key in config.template_list(&template_root) {
    let template = env
      .get_template(&format!(
        "{}/{}",
        input_base,
        template_key.display()
      ))
      .unwrap();
    for token in config.all_shorthand_tokens().iter() {
      let content = template.render(context!(token)).unwrap();
      let file_name = format!(
        "{}-{}.json",
        PathBuf::from(&template_key).file_stem().unwrap().display(),
        token.name
      );
      let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../website/content/tests/fixtures_auto/")
        .join(output_base)
        .join(file_name);
      write_file_with_mkdir(&path, &content)?;
    }
  }
  Ok(())
}
