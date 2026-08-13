use neodoc_config_maker::NeoConfig;
use anyhow::Result;

pub fn build_output_dirs(config: &NeoConfig) -> Result<()> {
  for shorthand in config.shorthand_list().iter() {
    let path = config
      .working_root
      .as_ref()
      .unwrap()
      .join(format!("{}_shorthand/generated", shorthand));
    println!("Creating: {}", &path.display());
    std::fs::create_dir_all(path)?;
  }
  Ok(())
}
