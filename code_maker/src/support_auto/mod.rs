use crate::utils::empty_dir::empty_dir;
use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn load_support_auto(config: &NeoConfig) -> Result<()> {
  let env = get_env()?;
  let output_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/parsers/support_auto");
  empty_dir(&output_dir)?;
  for file in [
    "mod.rs",
    "all_single_shorthand_tokens.rs",
    "normal_text_characters.rs",
  ]
  .iter()
  {
    let template =
      env.get_template(&format!("support_auto/{}", file)).unwrap();
    let content = template
      .render(context!(
        tokens => config.all_shorthand_tokens()
      ))
      .unwrap();
    let path = output_dir.join(file);
    dbg!(&path);
    write_file_with_mkdir(&path, &content)?;
  }
  Ok(())
}

// fn mod_file(config: &NeoConfig) -> Result<()> {
//   let template_id = "text_auto/mod.rs";
//   let template = env.get_template(template_id).unwrap();
//   let content = template
//     .render(context!(
//       shorthands => config.basic_shorthands()
//     ))
//     .unwrap();
//   let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
//     .join("../neodoc/src/parsers/text_auto/mod.rs");
//   //  write_file_with_mkdir(&path, &content)?;
//   Ok(())
// }
