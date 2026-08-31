pub mod attribute;
pub mod attribute_key;
pub mod attribute_value;
pub mod close_token;
pub mod flag;
pub mod flag_first_word;
pub mod flag_first_word_escaped;
pub mod flag_first_word_text;
pub mod metadatas;
pub mod normal_content;
pub mod open_token;
pub mod single_line_ending_into_space;
pub mod single_newline_not_followed_by_backtick_or_pipe;
pub mod single_whitespace_not_followed_by_backtick_or_pipe;

use crate::Input;
use crate::content::Content;
use crate::text::escaped_backslash_character::escaped_backslash_character;
use crate::text::escaped_extra_character::escaped_extra_character;
use crate::text::escaped_shorthand_character::escaped_shorthand_character;
use crate::text::single_shorthand_character::single_shorthand_character;
use close_token::close_token;
use metadatas::metadatas;
use nom::branch::alt;
use nom::multi::many0;
use nom::{IResult, Parser};
use normal_content::normal_content;
use open_token::open_token;

pub fn code_shorthand(mut input: Input) -> IResult<Input, Content> {
  input.extra = vec!["code_shorthand"];
  let (input, _) = open_token.parse(input)?;
  let (input, mut contents) = many0(alt((
    normal_content,
    escaped_extra_character,
    escaped_shorthand_character,
    single_shorthand_character,
    escaped_backslash_character,
  )))
  .parse(input)?;
  // Trim trailing space off the last item if it's Content::Text
  if let Some(Content::Text {
    content, r#type, ..
  }) = contents.last_mut()
    && r#type.as_str() == "text"
  {
    *content = content.trim_end().to_string();
  }
  let (input, metadatas) = metadatas.parse(input)?;
  let (input, _) = close_token.parse(input)?;
  let output = Content::Span {
    attrs: metadatas.attrs,
    content: contents,
    flags: vec![],
    subtype: "code".to_string(),
    r#type: "shorthand".to_string(),
    template: "default".to_string(),
  };
  Ok((input, output))
}

#[cfg(test)]
mod tests {
  #![allow(warnings)]
  use super::*;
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

  // TO Add:
  // - can be empty with flags (empty with attrs already in place)
  // - flag and attr order is arbitrary
  //
  // - For the code spans, there's no need to escape any other
  // tokens. Everything is treated as text directly. (Pipes
  // must still be escaped though
  //
  // - Confirm all the other shorthands don't require
  // escaping with tests.
  //

  #[test]
  fn code_shorthand_json_runner() {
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
      let raw_file = &fs::read_to_string(f.path()).unwrap();
      match serde_json::from_str::<TestFixture>(&raw_file) {
        Ok(test_json) => {
          println!("{}", &test_json.description);
          let test_input =
            Input::new_extra(&test_json.given, vec![]);
          let function_result = code_shorthand.parse(test_input);
          match test_json.status {
            TestFixtureStatus::Ok(left) => match function_result {
              Ok(response) => {
                let right =
                  serde_json::to_value(&response.1).unwrap();
                assert_eq!(
                  left,
                  right,
                  "\n\nERROR: {}\n{}",
                  &test_json.description,
                  f.path().display()
                );
                assert_eq!(
                  &test_json.remainder,
                  response.0.fragment(),
                  "\n\nERROR: {}\n{}\n\n",
                  "Got wrong remainder",
                  f.path().display()
                );
              }
              Err(e) => {
                panic!(
                  "\n\nERROR: {}\n{}\n\n{:?}\n\n",
                  &test_json.description,
                  f.path().display(),
                  e
                );
              }
            },
            TestFixtureStatus::Err(intentional_error) => {
              assert!(
                function_result.is_err(),
                "\n\nERROR: Should have failed but didn't:\n{}\n{}\n\n",
                &test_json.description,
                f.path().display()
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

  // #[test]
  // fn code_shorthand_json_runner() {
  //   let mut test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  //   test_dir.push("content/tests/fixtures/code_shorthand");
  //   for f in WalkDir::new(test_dir)
  //     .into_iter()
  //     .filter_map(|e| e.ok())
  //     .filter(|e| e.path().is_file())
  //     .filter(|e| {
  //       e.path().extension().unwrap_or(OsStr::new("")) == "json"
  //     })
  //   {
  //     let content = &fs::read_to_string(f.path()).unwrap();
  //     let test: TestFixture =
  //       serde_json::from_str(content).unwrap();
  //     println!("{}", &test.description);
  //     let input = Input::new_extra(&test.given, vec![]);
  //     let result = code_shorthand.parse(input);
  //     match test.status {
  //       TestFixtureStatus::Ok(left) => {
  //         let right =
  //           serde_json::to_value(&result.as_ref().unwrap().1)
  //             .unwrap();
  //         assert_eq!(left, right, "\n\n{}\n\n", &test.description);
  //         assert_eq!(
  //           &test.remainder,
  //           *result.unwrap().0.fragment(),
  //           "\n\n{}\n\n",
  //           &test.description
  //         );
  //       }
  //       TestFixtureStatus::Error(e) => {
  //         assert!(
  //           result.is_err(),
  //           "\n\nERROR: Should have failed but didn't:\n{}\n\n",
  //           &test.description
  //         );
  //       }
  //     }
  //   }
  // }

  //
}
