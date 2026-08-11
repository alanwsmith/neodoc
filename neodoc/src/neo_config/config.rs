#![allow(unused)]
use crate::neo_config::NeoConfig;
use crate::neo_config::Shorthand;

impl NeoConfig {
  pub fn new() -> NeoConfig {
    let mut shorthands = vec![];
    shorthands.push(Shorthand::new(
      "code", "`", "backtick", "`", "backtick",
    ));
    shorthands.push(Shorthand::new(
      "code", "`", "backtick", "`", "backtick",
    ));
    shorthands.push(Shorthand::new(
      "custom",
      "<",
      "less_than",
      ">",
      "greater_than",
    ));
    shorthands.push(Shorthand::new(
      "emphasis",
      "_",
      "underscore",
      "_",
      "underscore",
    ));
    shorthands
      .push(Shorthand::new("footnote", "^", "caret", "^", "caret"));
    shorthands.push(Shorthand::new(
      "highlight",
      "!",
      "plus_sign",
      "!",
      "plus_sign",
    ));
    shorthands.push(Shorthand::new(
      "html",
      "(",
      "plus_sign",
      ")",
      "plus_sign",
    ));
    shorthands.push(Shorthand::new(
      "image",
      "+",
      "plus_sign",
      "+",
      "plus_sign",
    ));
    shorthands.push(Shorthand::new(
      "link",
      ">",
      "greater_than",
      ">",
      "greater_than",
    ));
    shorthands.push(Shorthand::new(
      "strong", "*", "asterisk", "*", "asterisk",
    ));
    shorthands
      .push(Shorthand::new("strike", "~", "tilde", "~", "tilde"));

    NeoConfig { shorthands }

    //
  }
}
