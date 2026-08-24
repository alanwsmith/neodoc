use crate::NeoConfig;
use crate::Shorthand;
use crate::special_character::SpecialCharacter;

impl NeoConfig {
  pub fn new() -> NeoConfig {
    NeoConfig {
      special_characters: vec![
        SpecialCharacter::new("astrisk", "*"),
        SpecialCharacter::new("at_sign", "@"),
        SpecialCharacter::new("backslash", "\\"),
        SpecialCharacter::new("backtick", "`"),
        SpecialCharacter::new("caret", "^"),
        SpecialCharacter::new("close_paren", ")"),
        SpecialCharacter::new("close_square_bracked", "]"),
        SpecialCharacter::new("colon", ":"),
        SpecialCharacter::new("exclamation_point", "!"),
        SpecialCharacter::new("greater_than", ">"),
        SpecialCharacter::new("less_than", "<"),
        SpecialCharacter::new("octothorpe", "#"),
        SpecialCharacter::new("open_paren", "("),
        SpecialCharacter::new("open_square_bracked", "["),
        SpecialCharacter::new("pipe", "|"),
        SpecialCharacter::new("plus_sign", "+"),
        SpecialCharacter::new("semicolon", ";"),
        SpecialCharacter::new("tilde", "~"),
        SpecialCharacter::new("underline", "_"),
      ],

      // TODO: Add shorthands with different outputs:
      // named/custom, footnote_link,
      // footnote_return, html, image
      // link, underline
      shorthands: vec![
        // Shorthand::new_named_span(
        //   "custom",
        //   "<",
        //   "less_than",
        //   ">",
        //   "greater_than",
        //   ("`", "`", "`", "`"),
        // ),
        Shorthand::new_code(
          "code",
          "`",
          "backtick",
          "`",
          "backtick",
          "code",
          ("`", "`", "`", "`"),
        ),
        Shorthand::new_default(
          "emphasis",
          ";",
          "semicolon",
          ";",
          "semicolon",
          "em",
          (";", ";", ";", ";"),
        ),
        Shorthand::new_default(
          "mark",
          "!",
          "exclamation_point",
          "!",
          "exclamation_point",
          "mark",
          ("!", "!", "!", "!"),
        ),
        Shorthand::new_default(
          "strong",
          "*",
          "asterisk",
          "*",
          "asterisk",
          "strong",
          ("*", "*", "*", "*"),
        ),
        Shorthand::new_default(
          "strike",
          "~",
          "tilde",
          "~",
          "tilde",
          "strike",
          ("*", "*", "*", "*"),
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
