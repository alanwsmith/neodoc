#![allow(unused)]
use std::path::PathBuf;

use crate::neo_config::NeoConfig;
use crate::neo_config::Shorthand;

impl NeoConfig {
  pub fn new(working_root: Option<&str>) -> NeoConfig {
    let shorthands = vec![
      Shorthand::new("code", "`", "backtick", "`", "backtick"),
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
        "_",
        "underscore",
        "_",
        "underscore",
      ),
      Shorthand::new("footnote", "^", "caret", "^", "caret"),
      Shorthand::new(
        "highlight",
        "!",
        "plus_sign",
        "!",
        "plus_sign",
      ),
      Shorthand::new("html", "(", "plus_sign", ")", "plus_sign"),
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
    ];

    NeoConfig {
      shorthands,
      working_root: working_root.map(PathBuf::from),
    }
  }
}
