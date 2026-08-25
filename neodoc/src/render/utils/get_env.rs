use crate::neo_error::NeoError;
use crate::render::functions::plain_text::plain_text;
use crate::render::functions::safe_text::safe_text;
use crate::render::functions::text::text;
use crate::render::functions::url_text::url_text;
use include_dir::{Dir, include_dir};
use minijinja::Environment;
use minijinja::syntax::SyntaxConfig;

static DEFAULT_TEMPLATES: Dir<'_> =
  include_dir!("$CARGO_MANIFEST_DIR/src/html_templates");

pub fn get_env() -> Result<Environment<'static>, NeoError> {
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
  let glob = "**/*.neoj";
  for entry in DEFAULT_TEMPLATES.find(glob).unwrap() {
    if let Some(file) = DEFAULT_TEMPLATES.get_file(entry.path()) {
      let template_key =
        file.path().with_extension("").display().to_string();
      // dbg!(&template_key);
      match env.add_template_owned(
        template_key,
        file.contents_utf8().unwrap(),
      ) {
        Ok(_) => {
          // TODO: nothing here
        }
        Err(_e) => {
          // dbg!(e);
          // TODO: Signal error up the chain
        }
      }
    }
  }
  env.add_function("plain_text", plain_text);
  env.add_function("safe_text", safe_text);
  env.add_function("text", text);
  env.add_function("url_text", url_text);
  Ok(env)
}
