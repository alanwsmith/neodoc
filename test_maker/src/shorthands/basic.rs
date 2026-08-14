use crate::utils::get_env::get_env;
use anyhow::Result;
use minijinja::context;
use neodoc_config_maker::NeoConfig;
use std::fs;
use std::path::PathBuf;

pub fn make_basic_shorthand_tests(
  config: &NeoConfig
) -> Result<()> {
  let key = "basic";
  let template_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("templates/shorthands")
    .join(key);
  //
  let env = get_env()?;
  for shorthand in config.default_shorthands().iter() {
    dbg!(shorthand);
    // let tokens = config.tokens_for_shorthand(shorthand).unwrap();
    // // let start_token =wrapper_tokens.0, wrapper_tokens.0);
    // // let end_token =
    // //   format!("{}{}", wrapper_tokens.1, wrapper_tokens.1);
    // for template_key in config.template_list(&template_root) {
    //   let template_id =
    //     format!("shorthands/{}/{}", key, template_key.display());
    //   let template = env.get_template(&template_id).unwrap();
    //   let output =
    //     template.render(context!(shorthand, tokens)).unwrap();
    //   println!("{}", output);
    // }
  }
  Ok(())
}

// pub fn just_text(config: &NeoConfig) -> Result<()> {
//   let type_key = "basic";
//   let dir_key = "tag/ok";
//   let file_key = "just_text.json";
//   //
//   let template_path =
//     format!("{}/{}/{}", type_key, dir_key, file_key);
//   //
//   let template = env.get_template(&template_path).unwrap();
//   for shorthand in config.default_shorthands().iter() {
//     let wrapper_tokens =
//       config.tokens_for_shorthand(shorthand).unwrap();
//     let start_token =
//       format!("{}{}", wrapper_tokens.0, wrapper_tokens.0);
//     let end_token =
//       format!("{}{}", wrapper_tokens.1, wrapper_tokens.1);
//     let output = template
//       .render(context!(start_token, end_token, shorthand,))
//       .unwrap();
//     let path = config.working_root.as_ref().unwrap().join(format!(
//       "{}_shorthand/{}/{}",
//       shorthand, dir_key, file_key
//     ));
//     println!("Making: {}", &path.display());
//     //   fs::write(path, output)?;
//   }
//   Ok(())
// }
