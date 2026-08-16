use crate::state::State;
use anyhow::Result;
use include_dir::{Dir, include_dir};

static DEFAULT_TEMPLATES: Dir<'_> =
  include_dir!("$CARGO_MANIFEST_DIR/src/html_templates");

pub fn render(state: State) -> Result<State> {
  Ok(state)
}
