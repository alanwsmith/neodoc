use crate::utils::get_env::get_env;
use crate::utils::write_file_with_mkdir::write_file_with_mkdir;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::path::PathBuf;

pub fn deploy_normal_text(config: &NeoConfig) -> Result<()> {
  ok_tests(config)?;
  single_shorthand_character(config)?;
  Ok(())
}

pub fn ok_tests(config: &NeoConfig) -> Result<()> {
  let env = get_env()?;
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates/normal_text/ok");
  for template_key in config.template_list(&template_root) {
    let template_id =
      format!("normal_text/ok/{}", template_key.display());
    let template = env.get_template(&template_id).unwrap();
    let content = template.render(context!()).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../website/content/tests/fixtures_auto/normal_text/ok")
      .join(&template_key);
    write_file_with_mkdir(&path, &content)?;
  }
  Ok(())
}

pub fn single_shorthand_character(
  config: &NeoConfig
) -> Result<()> {
  let env = get_env()?;
  let template = env
    .get_template(
      "normal_text/auto/single-shorthand-character-at-eof.json",
    )
    .unwrap();
  for token in config.all_shorthand_tokens().iter() {
    let content = template.render(context!(token)).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join(
        "../website/content/tests/fixtures_auto/normal_text/auto/",
      )
      .join(format!(
        "single-shorthand-character-at-eof-{}.json",
        token.name
      ));
    write_file_with_mkdir(&path, &content)?;
  }

  // let content = template
  //   .render(context!(
  //     shorthands => config.basic_shorthands()
  //   ))
  //   .unwrap();
  // let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
  //   .join("../neodoc/src/parsers/text_auto/normal.rs");

  // let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
  //   .join("templates/text_shorthand_character");
  // for token in config.all_shorthand_tokens().iter() {
  //   for template_key in config.template_list(&template_root) {
  //     let template_id = format!(
  //       "text_shorthand_character/{}",
  //       template_key.display()
  //     );
  //     let template = env.get_template(&template_id).unwrap();
  //     let content = template.render(context!(token)).unwrap();
  //     let ok_or_err = template_key.parent().unwrap();
  //     let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
  //       .join("../website/content/tests/fixtures_auto/text/")
  //       .join(ok_or_err.display().to_string())
  //       .join(format!(
  //         "single-character-at-eof-{}.json",
  //         token.name
  //       ));
  //     write_file_with_mkdir(&path, &content)?;
  //   }
  // }

  Ok(())
}
