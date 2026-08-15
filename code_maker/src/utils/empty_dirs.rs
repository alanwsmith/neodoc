use crate::utils::empty_dir::empty_dir;
use anyhow::Result;
use std::path::PathBuf;

pub fn empty_dirs() -> Result<()> {
  for dir in [
    "../neodoc/src/parsers/shorthand_auto",
    "../neodoc/src/parsers/text_auto",
    "../neodoc/src/test_runner_auto",
  ]
  .iter()
  {
    let target_dir =
      PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir);
    empty_dir(&target_dir)?;
  }
  Ok(())
}
