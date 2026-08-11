use crate::TestBuilder;
use anyhow::Result;

impl TestBuilder {
  pub fn build_output_dirs(&self) -> Result<()> {
    for shorthand in self.config.shorthands.iter() {
      dbg!(&shorthand);
      //   let output_dir = self
      //     .output_root
      //     .join(format!("{}_shorthand/generated", shorthand.1.key));
      //   std::fs::create_dir_all(output_dir)?;
    }
    Ok(())
  }
}
