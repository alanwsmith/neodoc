use std::collections::BTreeMap;

use crate::NeoConfig;
use crate::Shorthand;
// use crate::special_character::SpecialCharacter;

impl NeoConfig {
  pub fn new() -> NeoConfig {
    let mut special_characters = BTreeMap::new();
    special_characters
      .insert("*".to_string(), "astrisk".to_string());
    special_characters
      .insert("@".to_string(), "at_sign".to_string());
    special_characters
      .insert("\\".to_string(), "backslash".to_string());
    special_characters
      .insert("`".to_string(), "backtick".to_string());
    special_characters.insert("^".to_string(), "caret".to_string());
    special_characters
      .insert(")".to_string(), "close_paren".to_string());
    special_characters
      .insert("]".to_string(), "close_square_bracked".to_string());
    special_characters.insert(":".to_string(), "colon".to_string());
    special_characters
      .insert("!".to_string(), "exclamation_point".to_string());
    special_characters
      .insert(">".to_string(), "greater_than".to_string());
    special_characters
      .insert("<".to_string(), "less_than".to_string());
    special_characters
      .insert("#".to_string(), "octothorpe".to_string());
    special_characters
      .insert("(".to_string(), "open_paren".to_string());
    special_characters
      .insert("[".to_string(), "open_square_bracked".to_string());
    special_characters.insert("|".to_string(), "pipe".to_string());
    special_characters
      .insert("+".to_string(), "plus_sign".to_string());
    special_characters
      .insert(";".to_string(), "semicolon".to_string());
    special_characters.insert("~".to_string(), "tilde".to_string());
    special_characters
      .insert("_".to_string(), "underline".to_string());

    NeoConfig {
      special_characters,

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
        // Shorthand::new_code(
        //   "code",
        //   "`",
        //   "backtick",
        //   "`",
        //   "backtick",
        //   "code",
        //   ("`", "`", "`", "`"),
        // ),
        Shorthand::new_default(
          "emphasis",
          "em",
          vec![";", ";", ";", ";"],
        ),
        Shorthand::new_default(
          "mark",
          "mark",
          vec!["!", "!", "!", "!"],
        ),
        Shorthand::new_default(
          "strong",
          "strong",
          vec!["*", "*", "*", "*"],
        ),
        Shorthand::new_default(
          "strike",
          "strike",
          vec!["~", "~", "~", "~"],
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
