#!/usr/bin/env cargo -Zscript

---
[dependencies]
minijinja = { version= "2.24.0", features = ["custom_syntax", "debug", "loader"] }
serde = { version = "1.0.229", features = ["derive"] }
thiserror = "2.0.20"
---

use minijinja::context;
use minijinja::path_loader;
use minijinja::syntax::SyntaxConfig;
use minijinja::Environment;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
  #[error("io error: {0}")]
  IO(std::io::Error),
  #[error("serde_json error: {0}")]
  MiniJinja(minijinja::Error),
}

impl From<minijinja::Error> for Error {
  fn from(e: minijinja::Error) -> Self {
    Error::MiniJinja(e)
  }
}

impl From<std::io::Error> for Error {
  fn from(e: std::io::Error) -> Self {
    Error::IO(e)
  }
}

fn main() -> Result<(), Error> {
  let config = Config::new()?;
  let env = get_env()?;
  make_shorthand_tag_fails(&config, &env)?;
  println!("Porcess complete");
  Ok(())
}

fn make_shorthand_tag_fails(
  config: &Config,
  env: &Environment,
) -> Result<(), Error> {
  for shorthand in config.shorthands.iter() {
    let path = PathBuf::from(
    format!("../fixtures/content/text/err/batch--shorthand-tag-fails--{}.json", shorthand.name));
    let template = env.get_template(
      "content/text/err/batch--shorthand-tag-fails--XXX.json",
    )?;
    let content = template.render(context!(shorthand))?;
    fs::write(path, &content)?;
  }

  Ok(())
}

fn get_env() -> Result<Environment<'static>, Error> {
  let mut env = Environment::new();
  env.set_loader(path_loader("templates"));
  env.set_syntax(
    SyntaxConfig::builder()
      .block_delimiters("[!", "!]")
      .variable_delimiters("[@", "@]")
      .comment_delimiters("[#", "#]")
      .build()
      .unwrap(),
  );
  Ok(env)
}

#[derive(Debug, Deserialize, Serialize)]
struct Config {
  shorthands: Vec<Shorthand>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Shorthand {
  name: String,
  token: String,
  token_name: String,
}

impl Shorthand {
  fn new(
    name: &str,
    token: &str,
    token_name: &str,
  ) -> Shorthand {
    Shorthand {
      name: name.to_string(),
      token: token.to_string(),
      token_name: token_name.to_string(),
    }
  }
}

impl Config {
  fn new() -> Result<Config, Error> {
    Ok(Config {
      shorthands: vec![
        Shorthand::new("code", "`", "backtick"),
        Shorthand::new("emphasis", ";", "semicolon"),
        Shorthand::new("footnote_link", "^", "caret"),
        Shorthand::new("footnote_return", "@", "at_sign"),
        Shorthand::new("image", "!", "exclamation_point"),
        Shorthand::new("link", ">", "greater_than"),
        Shorthand::new("mark", "+", "plus_sign"),
        Shorthand::new("strong", "*", "astrisk"),
        Shorthand::new("strike", "~", "tilde"),
        Shorthand::new("underline", "_", "underscore"),
      ],
    })
  }
}
