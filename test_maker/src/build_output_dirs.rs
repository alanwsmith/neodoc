use anyhow::Result;
use neodoc::neo_config::NeoConfig;

pub fn build_output_dirs(config: &NeoConfig) -> Result<()> {
  for token in config.token_list().unwrap().iter() {
    let output_dir = config
      .test_root
      .as_ref()
      .unwrap()
      .join(format!("{}_shorthand/generated", token.name));
    println!("Creating: {}", output_dir.display());
    std::fs::create_dir_all(output_dir)?;
  }
  Ok(())
}
