// DEPRECATED: Each file builds its own dir
// if necessary. Delete this the next time you
// see it.
use anyhow::Result;
use neodoc_config_maker::NeoConfig;

pub fn build_output_dirs(config: &NeoConfig) -> Result<()> {
  for shorthand in config.shorthand_list().iter() {
    let path = config
      .working_root
      .as_ref()
      .unwrap()
      .join(format!("{}_shorthand/generated", shorthand));
    println!("Creating: {}", &path.display());
    std::fs::create_dir_all(path)?;

    let path = config
      .working_root
      .as_ref()
      .unwrap()
      .join(format!("{}_shorthand_text/generated", shorthand));
    println!("Creating: {}", &path.display());
    std::fs::create_dir_all(path)?;
  }
  Ok(())
}
