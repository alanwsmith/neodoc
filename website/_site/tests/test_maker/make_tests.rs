#!/usr/bin/env cargo -Zscript

---
[package]
edition = "2024"

[dependencies]
chrono = "0.4.38"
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
  empty_dirs(&config)?;
  // make_all_shorthand_tokens(&config, &env)?;
  // make_limited_shorthand_tokens(&config, &env)?;
  let timestamp = chrono::prelude::Local::now();
  println!(
    "Porcess complete: {}",
    timestamp.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
  );
  Ok(())
}

fn empty_dirs(config: &Config) -> Result<(), Error> {
  let base_dir = PathBuf::from("../fixtures");
  let content_dir = base_dir.join("content");
  //
  let shorthand_base_dir = content_dir.join("shorthand");
  for shorthand in config.shorthands.iter() {
    let shorthand_ok_batch_dir =
      shorthand_base_dir.join(&shorthand.name).join("ok-batch");
    empty_dir(&shorthand_ok_batch_dir)?;
    let shorthand_err_batch_dir =
      shorthand_base_dir.join(&shorthand.name).join("err-batch");
    empty_dir(&shorthand_err_batch_dir)?;
  }

  let text_base_dir = content_dir.join("text");
  for text_item in ["normal", "escaped"].iter() {
    let text_ok_batch_dir =
      text_base_dir.join(&text_item).join("ok-batch");
    empty_dir(&text_ok_batch_dir);
    let text_err_batch_dir =
      text_base_dir.join(&text_item).join("err-batch");
    empty_dir(&text_err_batch_dir);
  }
  Ok(())
}

fn make_all_shorthand_tokens(
  config: &Config,
  env: &Environment,
) -> Result<(), Error> {
  let prefix = "templates/all_shorthand_tokens";
  for shorthand in config.shorthands.iter() {
    for entry in glob(&format!("{}/**/*.json5", prefix))? {
      let start_path = entry?;
      let template =
        env.get_template(&start_path.display().to_string())?;
      let path = PathBuf::from(format!(
        "../fixtures/{}/{}{}.json5",
        start_path
          .strip_prefix(prefix)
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
    }
  }
  Ok(())
}

fn make_limited_shorthand_tokens(
  config: &Config,
  env: &Environment,
) -> Result<(), Error> {
  //

  let prefix = "templates/limited_shorthand_tokens";
  for shorthand in config.shorthands.iter() {
    for entry in glob(&format!("{}/**/*.json5", prefix))? {
      let start_path = entry?;
      let template =
        env.get_template(&start_path.display().to_string())?;
      let path = PathBuf::from(format!(
        "../fixtures/{}/{}{}.json5",
        start_path
          .strip_prefix(prefix)
          .unwrap()
          .parent()
          .unwrap()
          .display()
          .to_string(),
        start_path.file_stem().unwrap().display().to_string(),
        shorthand.name
      ));
      let current_target = path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .display()
        .to_string();
      if shorthand.name != current_target {
        let content = template.render(context!(shorthand))?;
        write_with_mkdir(&path, &content)?;
      }
    }
  }

  //
  Ok(())
}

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
  open_token: String,
  open_token_name: String,
  open_token_html: String,
  close_token: String,
  close_token_name: String,
  close_token_html: String,
}

impl Shorthand {
  fn new(
    name: &str,
    open_token: &str,
    open_token_name: &str,
    open_token_html: &str,
    close_token: &str,
    close_token_name: &str,
    close_token_html: &str,
  ) -> Shorthand {
    Shorthand {
      name: name.to_string(),
      open_token: open_token.to_string(),
      open_token_name: open_token_name.to_string(),
      open_token_html: open_token_html.to_string(),
      close_token: close_token.to_string(),
      close_token_name: close_token_name.to_string(),
      close_token_html: close_token_html.to_string(),
    }
  }
}

impl Config {
  fn new() -> Result<Config, Error> {
    Ok(Config {
      shorthands: vec![
        Shorthand::new(
          "code", "`", "backtick", "`", "`", "backtick", "`",
        ),
        Shorthand::new(
          "emphasis",
          ";",
          "semicolon",
          ";",
          ";",
          "semicolon",
          ";",
        ),
        Shorthand::new(
          "footnote_link",
          "^",
          "caret",
          "^",
          "^",
          "caret",
          "^",
        ),
        Shorthand::new(
          "footnote_return",
          "@",
          "at_symbol",
          "@",
          "@",
          "at_symbol",
          "@",
        ),
        Shorthand::new(
          "html",
          "(",
          "open_paren",
          "(",
          ")",
          "close_paren",
          ")",
        ),
        Shorthand::new(
          "image",
          "%",
          "percent_sign",
          "%",
          "%",
          "percent_sign",
          "%",
        ),
        Shorthand::new(
          "kbd",
          "{",
          "open_curly_bracket",
          "{",
          "}",
          "close_curly_bracket",
          "}",
        ),
        Shorthand::new(
          "link",
          ">",
          "greater_than",
          "&gt;",
          ">",
          "greater_than",
          "&gt;",
        ),
        Shorthand::new(
          "mark",
          "!",
          "exclamation_point",
          "!",
          "!",
          "exclamation_point",
          "!",
        ),
        Shorthand::new(
          "span",
          "<",
          "open_paren",
          "&lt;",
          ">",
          "close_paren",
          "&gt;",
        ),
        Shorthand::new(
          "strong", "*", "astrisk", "*", "*", "astrisk", "*",
        ),
        Shorthand::new(
          "strike", "~", "tilde", "~", "~", "tilde", "~",
        ),
        Shorthand::new(
          "underline",
          "_",
          "underscore",
          "_",
          "_",
          "underscore",
          "_",
        ),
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

pub fn empty_dir(dir: &PathBuf) -> Result<(), Error> {
  if let Ok(exists) = dir.try_exists() {
    if exists {
      for entry in dir.read_dir()? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
          fs::remove_dir_all(path)?;
        } else {
          fs::remove_file(path)?;
        }
      }
    }
  }
  Ok(())
}
