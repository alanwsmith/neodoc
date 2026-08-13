#[cfg(test)]
mod tests {
  #![allow(warnings)]

  use crate::content::Content;
  use crate::shorthand::code::code_shorthand;
  use crate::{Input, content_parts};
  use crate::{content::test_text_span, metadata::Metadata};
  use nom::{IResult, Parser};
  use pretty_assertions::assert_eq;
  use rstest::rstest;
  use serde::Deserialize;
  use serde_json::Value;
  use std::collections::BTreeMap;
  use std::fs;
  use std::{ffi::OsStr, path::PathBuf};
  use walkdir::WalkDir;

  #[derive(Debug, Deserialize)]
  struct TestFixture {
    description: String,
    given: String,
    remainder: String,
    status: TestFixtureStatus,
    skip: bool,
    solo: bool,
    r#type: String,
  }

  #[derive(Debug, Deserialize)]
  #[serde(rename_all = "lowercase")]
  enum TestFixtureStatus {
    Ok(Value),
    Err(Value),
    Todo(Value),
  }

  enum Callable {
    Shorthand(fn(Input) -> IResult<Input, Content>),
  }

  #[test]
  fn test_function_runner() {
    let mut content_map: BTreeMap<&str, Callable> = BTreeMap::new();
    content_map.insert(
      "code_shorthand",
      Callable::Shorthand(code_shorthand),
    );

    let mut test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    test_dir
      .push("../website/content/tests/fixtures/code_shorthand");
    for f in WalkDir::new(test_dir)
      .into_iter()
      .filter_map(|e| e.ok())
      .filter(|e| e.path().is_file())
      .filter(|e| {
        e.path().extension().unwrap_or(OsStr::new("")) == "json"
      })
    {
      //

      let raw_file = &fs::read_to_string(f.path()).unwrap();
      match serde_json::from_str::<TestFixture>(&raw_file) {
        Ok(test_json) => {
          let test_input =
            Input::new_extra(&test_json.given, vec![]);
          // let function_result = match test_json.r#type.as_str() {
          //   "code_shorthand" => code_shorthand.parse(test_input),
          //   _ => {}
          // };
          // dbg!(function_result);
          // println!("{}", &test_json.description);
          //     let function_result = code_shorthand.parse(test_input);
          //     match test_json.status {
          //       TestFixtureStatus::Ok(left) => match function_result {
          //         Ok(response) => {
          //           let right =
          //             serde_json::to_value(&response.1).unwrap();
          //           assert_eq!(
          //             left,
          //             right,
          //             "\n\nERROR: {}\n{}",
          //             &test_json.description,
          //             f.path().display()
          //           );
          //           assert_eq!(
          //             &test_json.remainder,
          //             response.0.fragment(),
          //             "\n\nERROR: {}\n{}\n\n",
          //             "Got wrong remainder",
          //             f.path().display()
          //           );
          //         }
          //         Err(e) => {
          //           panic!(
          //             "\n\nERROR: {}\n{}\n\n{:?}\n\n",
          //             &test_json.description,
          //             f.path().display(),
          //             e
          //           );
          //         }
          //       },
          //       TestFixtureStatus::Err(intentional_error) => {
          //         assert!(
          //           function_result.is_err(),
          //           "\n\nERROR: Should have failed but didn't:\n{}\n{}\n\n",
          //           &test_json.description,
          //           f.path().display()
          //         );
          //       }
          //       TestFixtureStatus::Todo(_) => {
          //         println!("### TODO: {}", f.path().display());
          //       }
          //     };
        }
        Err(e) => {
          panic!(
            "\n\nERROR: {}\n\n{:?}\n\n",
            f.path().display(),
            e
          );
        }
      }

      //
    }
  }
}
