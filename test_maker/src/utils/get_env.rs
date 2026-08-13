use anyhow::Result;
use minijinja::syntax::SyntaxConfig;
use minijinja::{Environment, path_loader};

pub fn get_env() -> Result<Environment<'static>> {
  let mut env = Environment::new();
  env.set_debug(true);
  env.set_loader(path_loader("src/shorthands"));
  env.set_syntax(
    SyntaxConfig::builder()
      .line_statement_prefix("==")
      .block_delimiters("[!", "!]")
      .variable_delimiters("[@", "@]")
      .comment_delimiters("[#", "#]")
      .build()
      .unwrap(),
  );
  Ok(env)
}
