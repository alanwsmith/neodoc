use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_text_mod_file(config: &NeoConfig) -> Result<()> {
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/templates/text");
  let env = get_env()?;
  for template_key in config.template_list(&template_root) {
    let template_id = format!("text/{}", &template_key.display());
    // dbg!(&template_id);
    let template = env.get_template(&template_id).unwrap();
    let content = template
      .render(context!(
        shorthands => config.basic_shorthands()
      ))
      .unwrap();
    // dbg!(&content);
    let file_name =
      PathBuf::from(&template_key).file_name().unwrap().to_owned();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../neodoc/src/parsers/content/text_auto")
      .join(&file_name);
    // dbg!(&path);
    write_file_with_mkdir(&path, &content)?;
  }
  Ok(())
}
