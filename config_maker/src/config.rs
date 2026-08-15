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
          "mark",
          "!",
          "exclamation_point",
          "!",
          "exclamation_point",
        ),
        Shorthand::new(
          "html",
          "(",
          "open_paren",
          ")",
          "close_paren",
        ),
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
          "underscore",
        ),
      ],
    }
  }
}
