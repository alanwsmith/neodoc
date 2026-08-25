#!/usr/bin/env cargo -Zscript

---
[package]
edition = "2024"

[dependencies]
glob = "0.3.4"
minijinja = { version= "2.24.0", features = ["custom_syntax", "debug", "loader"] }
serde = { version = "1.0.229", features = ["derive"] }
thiserror = "2.0.20"
---

use glob::glob;
use glob::GlobError;
use glob::PatternError;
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
  #[error("pattern error: {0}")]
  PatternError(PatternError),
  #[error("glob error: {0}")]
  GlobError(GlobError),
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

impl From<PatternError> for Error {
  fn from(e: PatternError) -> Self {
    Error::PatternError(e)
  }
}

impl From<GlobError> for Error {
  fn from(e: GlobError) -> Self {
    Error::GlobError(e)
  }
}

fn main() -> Result<(), Error> {
  let config = Config::new()?;
  let env = get_env()?;
  make_shorthand_files(&config, &env)?;

  // let shorthands = vec![
  //   (
  //     "content/text/err/batch--shorthand-tag-fails--XXX.json",
  //     "../fixtures/content/text/err/batch--shorthand-tag-fails",
  //   ),
  //   (
  //     "content/text/err/batch--shorthand-tag-fails--XXX.json",
  //     "../fixtures/content/text/err/batch--shorthand-tag-fails",
  //   ),
  // ];
  // for sh in shorthands.iter() {
  //   println!("{}", &sh.1);
  //   make_shorthand_file(&config, &env, sh.0, sh.1)?;
  // }

  println!("Porcess complete");
  Ok(())

  //
}

fn make_shorthand_files(
  config: &Config,
  env: &Environment,
) -> Result<(), Error> {
  for shorthand in config.shorthands.iter() {
    for entry in glob("templates/shorthands/**/*.json5")? {
      let start_path = entry?;
      let template =
        env.get_template(&start_path.display().to_string())?;
      let path = PathBuf::from(format!(
        "../fixtures/{}/{}{}.json5",
        start_path
          .strip_prefix("templates/shorthands/")
          .unwrap()
          .parent()
          .unwrap()
          .display()
          .to_string(),
        start_path.file_stem().unwrap().display().to_string(),
        shorthand.name
      ));
      let content = template.render(context!(shorthand))?;
      write_with_mkdir(&path, &content)?;
      // dbg!(&start_path);
      // dbg!(&path);
    }
  }
  Ok(())
}

// fn make_shorthand_file(
//   config: &Config,
//   env: &Environment,
//   template_key: &str,
//   path_format: &str,
// ) -> Result<(), Error> {
//   for shorthand in config.shorthands.iter() {
//     let template = env.get_template(template_key)?;
//     let path = PathBuf::from(format!(
//       "{}--{}.json",
//       path_format, shorthand.name
//     ));
//     let content = template.render(context!(shorthand))?;
//     fs::write(path, &content)?;
//   }
//   Ok(())
// }

// fn make_shorthand_escaped_char_at_eof(
//   config: &Config,
//   env: &Environment,
// ) -> Result<(), Error> {
//   for shorthand in config.shorthands.iter() {
//     let key =
//     let path = PathBuf::from(
//     format!("../fixtures/content/text/err/batch--shorthand-escaped-char-at-eof--{}.json", shorthand.name));
//     let template = env.get_template(
//       "content/text/ok/escaped/batch--shorthand--fails--XXX.json",
//     )?;
//     let content = template.render(context!(shorthand))?;
//     fs::write(path, &content)?;
//   }
//   Ok(())
// }

fn get_env() -> Result<Environment<'static>, Error> {
  let mut env = Environment::new();
  env.set_loader(path_loader("./"));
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
        Shorthand::new("footnote_return", "@", "at_symbol"),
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

pub fn write_with_mkdir(
  output_path: &PathBuf,
  content: &str,
) -> Result<(), Error> {
  if let Some(parent_dir) = output_path.parent() {
    fs::create_dir_all(parent_dir)?;
  }
  fs::write(output_path, content)?;
  Ok(())
}
