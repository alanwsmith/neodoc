use crate::utils::empty_dir::empty_dir;
use anyhow::Result;
use std::path::PathBuf;

pub fn empty_dirs() -> Result<()> {
  let shorthand_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/parsers/shorthand");
  empty_dir(&shorthand_root)?;
  Ok(())
}
