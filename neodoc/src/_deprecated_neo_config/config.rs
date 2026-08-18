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
      Shorthand::new(
        "code",
        "`",
        "backtick",
        "`",
        "backtick",
        Some("code"),
      ),
      Shorthand::new(
        "custom",
        "<",
        "less_than",
        ">",
        "greater_than",
        Some("code"),
      ),
      Shorthand::new(
        "emphasis",
        ";",
        "semicolon",
        ";",
        "semicolon",
        Some("em"),
      ),
      Shorthand::new(
        "footnote",
        "^",
        "caret",
        "^",
        "caret",
        Some("neo-footnote"),
      ),
      Shorthand::new(
        "footnote_return",
        "@",
        "at_symbol",
        "@",
        "at_symbol",
        Some("neo-footnote-return"),
      ),
      Shorthand::new(
        "highlight",
        "!",
        "exclamation_point",
        "!",
        "exclamation_point",
        Some("mark"),
      ),
      Shorthand::new(
        "html",
        "(",
        "open_paren",
        ")",
        "close_paren",
        None,
      ),
      Shorthand::new(
        "image",
        "+",
        "plus_sign",
        "+",
        "plus_sign",
        None,
      ),
      Shorthand::new(
        "link",
        ">",
        "greater_than",
        ">",
        "greater_than",
        Some("a"),
      ),
      Shorthand::new(
        "strong",
        "*",
        "asterisk",
        "*",
        "asterisk",
        Some("strong"),
      ),
      Shorthand::new(
        "strike",
        "~",
        "tilde",
        "~",
        "tilde",
        Some("strike"),
      ),
      Shorthand::new(
        "underline",
        "_",
        "underscore",
        "_",
        "underline",
        Some("u"),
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
