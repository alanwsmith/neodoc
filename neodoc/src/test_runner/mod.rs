pub mod test_map;

#[cfg(test)]
mod tests {

  #![allow(warnings)]
  use crate::render::render;
  use crate::test_runner::test_map::{
    test_map, Callable, Returnable,
  };
  use crate::Input;
  use nom::{IResult, Parser};
  use pretty_assertions::assert_eq;
  use scraper::{Html, Selector};
  use serde::Deserialize;
  use serde_json::Value;
  use std::ffi::OsStr;
  use std::fs;
  use std::path::PathBuf;
  use walkdir::WalkDir;

  #[derive(Debug, Deserialize)]
  struct TestFixture {
    description: String,
    given: String,
    html: Option<HTMLStatus>,
    parser: String,
    remainder: Option<String>,
    status: TestFixtureStatus,
  }

  #[derive(Debug, Deserialize)]
  #[serde(rename_all = "lowercase")]
  enum TestFixtureStatus {
    Ok(Value),
    Err(Value),
    Todo(Value),
  }

  #[derive(Debug, Deserialize)]
  #[serde(rename_all = "lowercase")]
  enum HTMLStatus {
    Ok(String),
    Err(Value),
    Todo(),
  }

  #[test]
  fn test_function_runner() {
    let mut test_count = 1;
    let selector = Selector::parse("*").unwrap();
    let test_map = test_map().unwrap();
    let mut test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../website/content/tests/fixtures/");
    for test_file_path in WalkDir::new(test_dir)
      .into_iter()
      .filter_map(|e| e.ok())
      .filter(|e| e.path().is_file())
      .filter(|e| {
        e.path().extension().unwrap_or(OsStr::new("")) == "json5"
      })
    {
      let test_file_contents =
        &fs::read_to_string(test_file_path.path()).unwrap();
      match json5::from_str::<TestFixture>(&test_file_contents) {
        Ok(test_json) => {
          // REMINDER: Use this to solo tests based
          // on their given values.
          if &test_json.given != "" {
            // if &test_json.given == ";;**alfa**;;" {
            println!(
              "{}: {} - {}",
              test_count, &test_json.parser, &test_json.description
            );
            let test_input =
              Input::new_extra(&test_json.given, vec![]);
            match test_map.get(&test_json.parser) {
              Some(parser) => {
                let result = match parser {
                  Callable::Content(fx) => Returnable::content(
                    fx.clone().parse(test_input),
                  ),
                  Callable::Container(fx) => Returnable::container(
                    fx.clone().parse(test_input),
                  ),
                };
                match test_json.status {
                  TestFixtureStatus::Ok(left) => {
                    if result.is_err() {
                      result.error();
                      panic!(
                        "\n\n\x1b[31mERROR: Unexpected failure {}\x1b[0m\n{}",
                        &test_json.description,
                        test_file_path.path().display()
                      );
                    }
                    let right = result.json().unwrap();
                    assert_eq!(
                      left,
                      right.clone(),
                      "\n\n\x1b[31mERROR: {}\x1b[0m\n{}",
                      &test_json.description,
                      test_file_path.path().display()
                    );
                    assert_eq!(
                      test_json.remainder.unwrap(),
                      result.remainder().unwrap(),
                      "\n\n\x1b[31mERROR: {}\n{}\x1b[0m\n\n",
                      "Got wrong remainder",
                      test_file_path.path().display()
                    );
                    let request = format!(
                      r#"{{
                  "payloads": [{{
                    "key": "",
                    "input": {}
                  }}]
                  }}"#,
                      &right
                    );
                    // TODO: Handle missing stuff and errors here.
                    let state = render(&request);
                    match test_json.html.unwrap() {
                      HTMLStatus::Ok(target_html) => {
                        if state.payloads.len() > 0 {
                          let target_frag =
                            Html::parse_fragment(&target_html);
                          let result_html = &state.payloads[0]
                            .output
                            .as_ref()
                            .unwrap()
                            .as_ref()
                            .unwrap();
                          let result_frag =
                            Html::parse_fragment(&result_html);
                          let result_vec: Vec<_> =
                            result_frag.select(&selector).collect();
                          for (indx, left) in target_frag
                            .select(&selector)
                            .enumerate()
                          {
                            assert_eq!(
                              left.inner_html(),
                              result_vec[indx].inner_html(),
                              "\n\n\x1b[31mERROR: {}\x1b[0m",
                              &test_file_path.path().display()
                            );
                          }
                        } else {
                          // TODO: Add tests here for malformed templates
                          // causing errors loading the NeoJinja environment.
                          panic!(
                            "\n\n\x1b[31mERROR IN TEST FUNCTION RUNNER\nState did not load properly:\n{:?}\x1b[0m\n\n",
                            &state
                          );
                        }
                      }
                      HTMLStatus::Todo() => {
                        panic!("TODO HTMLStatus")
                      }
                      HTMLStatus::Err(_e) => {
                        panic!("HTMLStatus Error")
                      }
                    }
                  }
                  TestFixtureStatus::Err(_) => {
                    assert!(
                      result.is_err(),
                      "\n\n\x1b[31mERROR: Should have failed but didn't:\n{}\n{}\x1b[0m\n\n",
                      &test_json.description,
                      test_file_path.path().display()
                    );
                    // TODO: Add check to make sure HTML
                    // is also err here.
                  }
                  TestFixtureStatus::Todo(_) => {
                    println!(
                      "### TODO: {}",
                      test_file_path.path().display()
                    );
                  }
                };
              }
              None => {
                panic!(
                  "\n\n\x1b[31mERROR IN TEST FUNCTION RUNNER\nCount not find test_map key:\n{}\x1b[0m\n\n",
                  test_json.parser
                );
              }
            }
            test_count += 1;
          }
        }
        Err(e) => {
          panic!(
            "\n\n\x1b[31mERROR: {}\n\n{:?}\n\n{}\x1b[0m\n\n",
            &test_file_contents,
            test_file_path.path().display(),
            e
          );
        }
      }
    }
  }
}
