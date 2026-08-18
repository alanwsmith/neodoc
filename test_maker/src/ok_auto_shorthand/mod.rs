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
    let input_base = &format!("{}/ok_auto_shorthand", key);
    let output_base = &format!("{}/ok", key);
    let env = get_env()?;
    let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("templates")
      .join(input_base);
    for template_key in config.template_list(&template_root) {
      let template_id =
        format!("{}/{}", input_base, template_key.display());
      let template = env.get_template(&template_id).unwrap();
      for shorthand in config.basic_shorthands().iter() {
        dbg!(&shorthand);
        let output_file_name = format!(
          "{}_{}.json",
          template_key.file_stem().unwrap().display(),
          shorthand.key,
        );
        let content = template
          .render(context!(shorthand, template_key))
          .unwrap();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
          .join("../website/content/tests/fixtures_auto")
          .join(output_base)
          .join(&output_file_name);
        write_file_with_mkdir(&path, &content)?;
      }
    }
  }
  Ok(())
}
