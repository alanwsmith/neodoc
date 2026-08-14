pub mod basic;
use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_shorthand_mod_file(config: &NeoConfig) -> Result<()> {
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/templates/shorthand");
  let env = get_env()?;
  let template = env.get_template("shorthand/mod.rs").unwrap();
  let content = template
    .render(context!(
      shorthands => config.basic_shorthands()
    ))
    .unwrap();
  // dbg!(&content);
  let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/parsers/content/shorthand/mod.rs");
  // dbg!(&path);
  write_file_with_mkdir(&path, &content)?;
  Ok(())
}
