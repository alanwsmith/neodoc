#!/usr/bin/env cargo -Zscript

---
[dependencies]
anyhow = "1.0.104"
minijinja = "2.23.0"
serde = { version = "1.0.229", features = ["derive"] }
serde_json = "1.0.151"
---

use anyhow::Result;
use minijinja::Environment;
use minijinja::syntax::SyntaxConfig;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;

#[derive(Debug, Deserialize)]
struct Config {
  shorthands: BTreeMap<String, Shorthand>,
}

impl Config {
  fn tokens(self) -> Vec<String> {
    vec![]
  }
}

#[derive(Debug, Deserialize)]
struct Shorthand {
  tokens: Vec<Token>,
}

#[derive(Debug, Deserialize)]
struct Token {
  char: String,
  name: String,
}

fn main() -> Result<()> {
  let config =
    load_config("../../../content/tests/generators/config.json")?;
  Ok(())
}

fn get_env() -> Environment<'static> {
  let mut env = Environment::new();
  env.set_syntax(
    SyntaxConfig::builder()
      .block_delimiters("[!", "!]")
      .variable_delimiters("[@", "@]")
      .comment_delimiters("[#", "#]")
      .build()
      .unwrap(),
  );
  env
}

fn load_config(path: &str) -> Result<Config> {
  let text = fs::read_to_string(&path).unwrap();
  let config = serde_json::from_str::<Config>(text.as_str())?;
  Ok(config)

  // match path.try_exists() {
  //   Ok(exists) => {
  //     if exists == true {
  //       let text = fs::read_to_string(&path).unwrap();
  //       match serde_json::from_str::<Value>(text.as_str()) {
  //         Ok(data) => Ok(data),
  //         Err(_) => Err(format!(
  //           "Could not parse JSON file: {}",
  //           &path.display()
  //         )),
  //       }
  //     } else {
  //       Err(format!(
  //         "Could not read JSON file: {}",
  //         &path.display()
  //       ))
  //     }
  //   }
  //   Err(_) => {
  //     Err(format!("Could not read JSON file: {}", &path.display()))
  //   }
  // }

  //
}
