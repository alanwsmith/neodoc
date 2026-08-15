use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn deploy_normal_text(config: &NeoConfig) -> Result<()> {
  ok_tests(config)?;
  single_shorthand_character(config)?;
  Ok(())
}

pub fn ok_tests(config: &NeoConfig) -> Result<()> {
  let env = get_env()?;
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates/normal_text/ok");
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

pub fn single_shorthand_character(
  config: &NeoConfig
) -> Result<()> {
  let input_base = "normal_text/auto/shorthand-characters";
  let output_base = "normal_text/auto";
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
