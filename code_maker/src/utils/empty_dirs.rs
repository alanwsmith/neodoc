use crate::utils::empty_dir::empty_dir;
use anyhow::Result;
use std::path::PathBuf;

pub fn empty_dirs() -> Result<()> {
  let shorthand_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/parsers/content/shorthand_auto");
  empty_dir(&shorthand_root)?;
  let text_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/parsers/content/text_auto");
  empty_dir(&text_root)?;
  let test_runner_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("../neodoc/src/test_runner_auto");
  empty_dir(&test_runner_root)?;
  Ok(())
}
