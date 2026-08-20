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
      // code, named/custom, footnote_link,
      // footnote_return, html, image
      // link, underline
      shorthands: vec![
        // Shorthand::new_code(
        //   "code", "`", "backtick", "`", "backtick", "code",
        // ),
        Shorthand::new_default(
          "emphasis",
          ";",
          "semicolon",
          ";",
          "semicolon",
          "em",
        ),
        Shorthand::new_default(
          "mark",
          "!",
          "exclamation_point",
          "!",
          "exclamation_point",
          "mark",
        ),
        Shorthand::new_default(
          "strong", "*", "asterisk", "*", "asterisk", "strong",
        ),
        Shorthand::new_default(
          "strike", "~", "tilde", "~", "tilde", "strike",
        ),
      ],
    }
  }
}

impl Default for NeoConfig {
  fn default() -> Self {
    Self::new()
  }
}
