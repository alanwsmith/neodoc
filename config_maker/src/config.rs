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

      // TODO: Add shorthands with different outputs:
      // code, custom, footnote_link,
      // footnote_return, html, image
      // link, underline
      shorthands: vec![
        Shorthand::new(
          "emphasis",
          ";",
          "semicolon",
          ";",
          "semicolon",
          Some("em"),
        ),
        Shorthand::new(
          "mark",
          "!",
          "exclamation_point",
          "!",
          "exclamation_point",
          Some("mark"),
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
      ],
    }
  }
}
