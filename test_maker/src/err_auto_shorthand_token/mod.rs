use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn deploy(
  config: &NeoConfig,
  keys: &Vec<&str>,
) -> Result<()> {
  for key in keys {
    let input_base = &format!("{}/err_auto_shorthand_token", key);
    let output_base = &format!("{}/err", key);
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
          PathBuf::from(&template_key)
            .file_stem()
            .unwrap()
            .display(),
          token.name
        );
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
          .join("../website/content/tests/fixtures_auto/")
          .join(output_base)
          .join(file_name);
        write_file_with_mkdir(&path, &content)?;
      }
    }
  }
  Ok(())
}
