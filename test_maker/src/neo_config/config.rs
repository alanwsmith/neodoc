#![allow(unused)]
use crate::neo_config::NeoConfig;
use crate::neo_config::Shorthand;
use crate::neo_config::extra_character::ExtraCharacter;
use std::path::PathBuf;

impl NeoConfig {
  pub fn new(working_root: Option<&str>) -> NeoConfig {
    let backslash_character =
      ExtraCharacter::new("backslash", "\\\\");

    let extra_characters = vec![
      ExtraCharacter::new("colon", ":"),
      ExtraCharacter::new("pipe", "|"),
    ];

    let shorthands = vec![
      Shorthand::new("code", "`", "backtick", "`", "backtick"),
      Shorthand::new(
        "custom",
        "<",
        "less_than",
        ">",
        "greater_than",
      ),
      Shorthand::new(
        "emphasis",
        ";",
        "semicolon",
        ";",
        "semicolon",
      ),
      Shorthand::new("footnote", "^", "caret", "^", "caret"),
      Shorthand::new(
        "footnote_return",
        "@",
        "at_symbol",
        "@",
        "at_symbol",
      ),
      Shorthand::new(
        "highlight",
        "!",
        "exclamation_point",
        "!",
        "exclamation_point",
      ),
      Shorthand::new("html", "(", "open_paren", ")", "close_paren"),
      Shorthand::new("image", "+", "plus_sign", "+", "plus_sign"),
      Shorthand::new(
        "link",
        ">",
        "greater_than",
        ">",
        "greater_than",
      ),
      Shorthand::new("strong", "*", "asterisk", "*", "asterisk"),
      Shorthand::new("strike", "~", "tilde", "~", "tilde"),
      Shorthand::new(
        "underline",
        "_",
        "underscore",
        "_",
        "underline",
      ),
    ];

    NeoConfig {
      backslash_character,
      extra_characters,
      shorthands,
      working_root: working_root.map(PathBuf::from),
    }
  }
}
