use crate::Input;
use crate::metadata::Metadata;
use crate::shorthand::code::attribute_key::attribute_key;
use crate::shorthand::code::attribute_value::attribute_value;
use nom::{IResult, Parser};

pub fn attribute(mut input: Input) -> IResult<Input, Metadata> {
  input.extra.push("attribute");
  let (input, key) = attribute_key.parse(input)?;
  let (input, value) = attribute_value.parse(input)?;
  Ok((
    input,
    Metadata::Attribute {
      key: key.to_string(),
      value,
    },
  ))
}

#[cfg(test)]
mod tests {
  #![allow(warnings)]
  use super::*;
  use crate::content::Content;
  use crate::content::test_escaped_span;
  use crate::report::report;
  use crate::{content::test_text_span, metadata::Metadata};
  use pretty_assertions::assert_eq;
  use rstest::rstest;
  use serde::Deserialize;
  use serde_json::Value;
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

  // TODO: Verify shorthands work in the values
  //
  // TODO: Verify that if another shorthand is opened
  // but not closed in a value it fails
  //
  // TODO: Single backslash that's not a valid escape
  // fails in values.
  //
  // TODO: keys are always raw text.
  //
  // TODO: escaped characters aren't valid in keys?
  // or should they be?
  //
  // TODO: Verify non-alpha numeric characters work
  // in keys.

  #[test]
  fn code_shorthand_attribute_json_runner() {
    let mut test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    test_dir
      .push("content/tests/fixtures/code_shorthand_attribute");
    for f in WalkDir::new(test_dir)
      .into_iter()
      .filter_map(|e| e.ok())
      .filter(|e| e.path().is_file())
      .filter(|e| {
        e.path().extension().unwrap_or(OsStr::new("")) == "json"
      })
    {
      let raw_file = &fs::read_to_string(f.path()).unwrap();
      match serde_json::from_str::<TestFixture>(&raw_file) {
        Ok(test_json) => {
          println!("{}", &test_json.description);
          let test_input =
            Input::new_extra(&test_json.given, vec![]);
          let function_result = attribute.parse(test_input);
          match test_json.status {
            TestFixtureStatus::Ok(left) => match function_result {
              Ok(response) => {
                let right =
                  serde_json::to_value(&response.1).unwrap();
                assert_eq!(
                  left, right,
                  "\n\nERROR: {}",
                  &test_json.description
                );
                assert_eq!(
                  &test_json.remainder,
                  response.0.fragment(),
                  "\n\nERROR: {}\n\n",
                  "Got wrong remainder"
                );
              }
              Err(e) => {
                panic!(
                  "\n\nERROR: {}\n\n{:?}\n\n",
                  &test_json.description, e
                );
              }
            },
            TestFixtureStatus::Err(intentional_error) => {
              assert!(
                function_result.is_err(),
                "\n\nERROR: Should have failed but didn't:\n{}\n\n",
                &test_json.description
              );
            }
            TestFixtureStatus::Todo(_) => {
              println!("### TODO: {}", f.path().display());
            }
          };
        }
        Err(e) => {
          panic!(
            "\n\nERROR: {}\n\n{:?}\n\n",
            f.path().display(),
            e
          );
        }
      }
    }
  }

  // DEPRECATED: Move all this to the runner

  #[rstest]
  #[case("Backticks can be escaped in attribute value", "|alfa: bravo\\``charlie``", "alfa", vec![
    test_text_span("bravo"),
    test_escaped_span("`"),
    test_text_span("`charlie"),
  ])]
  fn code_shorthand_attribute_runner(
    #[case] description: &str,
    #[case] given: &str,
    #[case] expected_key: &str,
    #[case] expected_value: Vec<Content>,
  ) {
    let input = Input::new_extra(given, vec![]);
    match attribute.parse(input) {
      Ok(result) => {
        let left = Metadata::Attribute {
          key: expected_key.to_string(),
          value: expected_value,
        };
        assert_eq!(
          left, result.1,
          "\n\nFAILED: {}\n\n",
          description
        );
        assert_eq!(
          &"``",
          result.0.fragment(),
          "\n\nFAILED: {}\n\n",
          description
        );
      }
      Err(e) => {
        report(e);
        panic!("Parsing Error: {}", description);
      }
    }
  }

  #[rstest]
  #[case(
    "Empty lines between key and value fail",
    "|alfa:\n\nbravo"
  )]
  fn code_shorthand_attribute_error_runner(
    #[case] description: &str,
    #[case] given: &str,
  ) {
    let input = Input::new_extra(given, vec![]);
    let result = attribute.parse(input);
    assert!(result.is_err(), "\n\nFAILED: {}\n\n", description);
  }

  //
}
