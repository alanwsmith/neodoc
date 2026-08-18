use crate::NeoConfig;
use crate::Shorthand;
use crate::extra_character::ExtraCharacter;

impl NeoConfig {
  pub fn new() -> NeoConfig {
    NeoConfig {
      backslash_character: ExtraCharacter::new("backslash", "\\\\"),

      extra_characters: vec![
        ExtraCharacter::new("colon", ":"),
        ExtraCharacter::new("pipe", "|"),
      ],

      shorthands: vec![
        Shorthand::new(
          "code",
          "`",
          "backtick",
          "`",
          "backtick",
          Some("code"),
          None,
        ),
        Shorthand::new(
          "custom",
          "<",
          "less_than",
          ">",
          "greater_than",
          None,
          None,
        ),
        Shorthand::new(
          "emphasis",
          ";",
          "semicolon",
          ";",
          "semicolon",
          Some("em"),
          None,
        ),
        Shorthand::new(
          "footnote_link",
          "^",
          "caret",
          "^",
          "caret",
          Some("footnote-link"),
          None,
        ),
        Shorthand::new(
          "footnote_return",
          "@",
          "at_symbol",
          "@",
          "at_symbol",
          Some("footnote-return"),
          None,
        ),
        Shorthand::new(
          "mark",
          "!",
          "exclamation_point",
          "!",
          "exclamation_point",
          Some("mark"),
          None,
        ),
        Shorthand::new(
          "html",
          "(",
          "open_paren",
          ")",
          "close_paren",
          None,
          None,
        ),
        Shorthand::new(
          "image",
          "+",
          "plus_sign",
          "+",
          "plus_sign",
          None,
          None,
        ),
        Shorthand::new(
          "link",
          ">",
          "greater_than",
          ">",
          "greater_than",
          Some("a"),
          None,
        ),
        Shorthand::new(
          "strong",
          "*",
          "asterisk",
          "*",
          "asterisk",
          Some("strong"),
          None,
        ),
        Shorthand::new(
          "strike",
          "~",
          "tilde",
          "~",
          "tilde",
          Some("strike"),
          None,
        ),
        Shorthand::new(
          "underline",
          "_",
          "underscore",
          "_",
          "underscore",
          Some("span"),
          Some(
            r#" style=\"text-decoration: underline\" class=\"neo-underline\""#,
          ),
        ),
      ],
    }
  }
}
