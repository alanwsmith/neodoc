use crate::utils::empty_dir::empty_dir;
use anyhow::Result;
use std::path::PathBuf;

pub fn empty_dirs() -> Result<()> {
  let neodoc_dir =
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../neodoc/src");

  let shorthand_auto_dir =
    neodoc_dir.join("parsers/shorthand_auto");
  empty_dir(&shorthand_auto_dir)?;

  Ok(())
}
