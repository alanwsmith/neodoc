use anyhow::Result;
use include_dir::{Dir, include_dir};
use minijinja::Environment;
use minijinja::syntax::SyntaxConfig;

static DEFAULT_TEMPLATES: Dir<'_> =
  include_dir!("$CARGO_MANIFEST_DIR/src/html_templates");

pub fn get_env() -> Result<Environment<'static>> {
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
  for file in DEFAULT_TEMPLATES.files() {
    let template_key =
      file.path().with_extension("").display().to_string();
    env.add_template_owned(
      template_key,
      file.contents_utf8().unwrap(),
    )?;
  }
  Ok(env)
}
