use crate::NeoConfig;
use std::path::PathBuf;
use walkdir::WalkDir;

// A convenience function to get the
// list of json and rust template files
// from a given directory.
impl NeoConfig {
  pub fn template_list(
    &self,
    root_dir: &PathBuf,
  ) -> Vec<PathBuf> {
    WalkDir::new(root_dir)
      .into_iter()
      .filter_map(|e| e.ok())
      .filter(|e| e.path().is_file())
      .filter(|e| {
        e.path().extension().unwrap().to_str().unwrap() == "json"
          || e.path().extension().unwrap().to_str().unwrap() == "rs"
      })
      .filter(|e| {
        !e.file_name()
          .to_str()
          .map(|s| s.starts_with("."))
          .unwrap_or(false)
      })
      .map(|e| {
        e.path().strip_prefix(root_dir).unwrap().to_path_buf()
      })
      .collect()
  }
}
