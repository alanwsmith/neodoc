use crate::utils::get_files_with_extensions;
use crate::utils::get_files_with_extensions::get_files_with_extensions;
use anyhow::Result;
use minijinja::syntax::SyntaxConfig;
use minijinja::{Environment, path_loader};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn get_env() -> Result<Environment<'static>> {
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/templates");
  let mut env = Environment::new();
  env.set_debug(true);
  env.set_syntax(
    SyntaxConfig::builder()
      .line_statement_prefix("==")
      .block_delimiters("[!", "!]")
      .variable_delimiters("[@", "@]")
      .comment_delimiters("[#", "#]")
      .build()
      .unwrap(),
  );
  for template_path in
    get_files_with_extensions(&template_root, &vec!["rs"]).iter()
  {
    let content = fs::read_to_string(template_path)
      .unwrap()
      .replace("xxxshorthand_keyxxx", "[@ shorthand.key @]")
      .replace(
        "xxxshorthand_open_tokenxxx",
        "[@ shorthand.open_token @]",
      )
      .replace(
        "xxxshorthand_close_tokenxxx",
        "[@ shorthand.close_token @]",
      )
      .replace("//xxx ", "");
    let template_key =
      template_path.strip_prefix(&template_root).unwrap();
    env.add_template_owned(
      template_key.display().to_string(),
      content,
    );
  }
  Ok(env)
}
