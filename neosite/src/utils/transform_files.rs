#![allow(warnings)]
use crate::config::Config;
use crate::error::Error;
use crate::report::Report;
use crate::utils::*;
use minijinja::Value;
use minijinja::context;
use neodoc::parser::parse;
use neodoc::parsers::container::Container;
use neodoc::payload::Payload;
use neodoc::state::State;
use std::fs;
use std::path::PathBuf;
use tracing::{error, info};

pub async fn transform_files(
  config: &Config,
  _report: &mut Report,
) -> Result<(), Error> {
  info!("Transforming files");

  let content = fs::read_to_string("content/index.neo")?;

  match parse(&content) {
    Ok(result) => {
      dbg!(&result);
      let s = State {
        ok: None,
        err: None,
        payloads: vec![result],
      };
      // dbg!(s);

      // fs::write("_site/index.html", &content);
    }
    Err(e) => {
      dbg!(e);
    }
  }
  dbg!(&content);
  fs::write("_site/index.html", &content);

  // let data = load_json_and_metadata_v2(config)?;
  // let env = get_env(CONTENT_DIR, config.clone(), &data)?;
  // for pb in content_files(config.clone()).iter() {
  //   let page_data = get_page_data(pb)?;
  //   let template_name =
  //     pb.display().to_string().replacen(CONTENT_DIR, "", 1);
  //   let output_path = PathBuf::from(
  //     pb.display()
  //       .to_string()
  //       .replacen(CONTENT_DIR, OUTPUT_DIR, 1),
  //   );
  //   match env.get_template(&template_name) {
  //     Ok(template) => match template.render(context!(
  //       p => page_data,
  //       d => data,
  //       file_path => Value::from_safe_string(template_name)
  //     )) {
  //       Ok(content) => {
  //         let _ = write_file_with_mkdir(&output_path, &content);
  //       }
  //       Err(e) => {
  //         error!("Render error: {}", pb.display());
  //         let output = error_page(&e.to_string());
  //         let _ = write_file_with_mkdir(&output_path, &output);
  //         // let transform_error = TransformError::new(e);
  //         //dbg!(&transform_error);
  //         // print tmp single error
  //         // fs::write(
  //         //   "error.json",
  //         //   format!("{:?}", &transform_error),
  //         // )?;
  //         // report.transformErrors.push(transform_error);
  //       }
  //     },
  //     Err(e) => {
  //       error!("Template retreival error: {}", pb.display());
  //       let output = error_page(&e.to_string());
  //       let _ = write_file_with_mkdir(&output_path, &output);
  //       // let transform_error = TransformError::new(e);
  //       // dbg!(&transform_error);
  //       // print tmp single error
  //       // fs::write("error.json", format!("{:?}", &transform_error))?;
  //       // report.transformErrors.push(transform_error);
  //     }
  //   }
  // }

  //   //

  Ok(())
}
