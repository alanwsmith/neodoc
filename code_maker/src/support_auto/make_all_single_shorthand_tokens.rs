use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn make_all_single_shorthand_tokens(
  config: &NeoConfig
) -> Result<()> {
  let env = get_env()?;
  let template_id =
    "support_auto/all_single_shorthand_tokens/mod.rs";
  let template = env.get_template(template_id).unwrap();
  let content = template
    .render(context!(
      shorthands => config.basic_shorthands()
    ))
    .unwrap();
  let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../neodoc/src/parsers/support_auto/all_single_shorthand_tokens/mod.rs");
  write_file_with_mkdir(&path, &content)?;
  Ok(())
}
