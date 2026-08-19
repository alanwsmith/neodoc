///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

pub mod test_map;

#[cfg(test)]
mod tests {

  #![allow(warnings)]
  use crate::Input;
  use crate::render::render;
  use crate::test_runner_auto::test_map::{
    Callable, Returnable, test_map,
  };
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
  //xxx /* REMINDER: This prevents tests from attempting
  //xxx    to run in the template before it's been
  //xxx    filled in.
  #[ignore]
  //xxx */
  fn test_function_runner() {
    let mut test_count = 1;
    let selector = Selector::parse("*").unwrap();
    let test_map = test_map().unwrap();
    let mut test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("../website/content/tests/fixtures_auto/");
    for test_file_path in WalkDir::new(test_dir)
      .into_iter()
      .filter_map(|e| e.ok())
      .filter(|e| e.path().is_file())
      .filter(|e| {
        e.path().extension().unwrap_or(OsStr::new("")) == "json"
      })
    {
      let test_file_contents =
        &fs::read_to_string(test_file_path.path()).unwrap();
      match serde_json::from_str::<TestFixture>(&test_file_contents)
      {
        Ok(test_json) => {
          println!(
            "{}: {} - {}",
            test_count, &test_json.parser, &test_json.description
          );
          let test_input =
            Input::new_extra(&test_json.given, vec![]);
          match test_map.get(&test_json.parser) {
            Some(parser) => {
              let result = match parser {
                Callable::Content(fx) => {
                  Returnable::content(fx.clone().parse(test_input))
                }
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
                        // newlines and spaces are replaced with
                        // dots to make comparison easier.
                        // TODO: Use something better than this.

                        let result_vec: Vec<_> =
                          result_frag.select(&selector).collect();
                        for (indx, left) in
                          target_frag.select(&selector).enumerate()
                        {
                          assert_eq!(
                            left.inner_html(),
                            result_vec[indx].inner_html()
                          );
                        }

                        // assert_eq!(
                        //   target_frag
                        //     .select(&selector)
                        //     .next()
                        //     .unwrap()
                        //     .html(),
                        //   result_frag
                        //     .select(&selector)
                        //     .next()
                        //     .unwrap()
                        //     .html()
                        // );

                        // for left in target_frag.select(&selector) {
                        //   let right = result_frag
                        //     .select(&selector)
                        //     .next()
                        //     .unwrap();
                        //   assert_eq!(left.html(), right.html());
                        // }
                      } else {
                        // TODO: Add tests here for malformed templates
                        // causing errors loading the NeoJinja environment.
                        panic!(
                          "\n\n\x1b[31mERROR IN TEST FUNCTION RUNNER\nState did not load properly:\n{:?}\x1b[0m\n\n",
                          &state
                        );
                      }
                    }
                    HTMLStatus::Todo() => panic!("TODO HTMLStatus"),
                    HTMLStatus::Err(_e) => {
                      panic!("HTMLStatus Error")
                    }
                  }

                  // if let Ok(state) = render(&request) {

                  // if let Ok(state) = render(&request) {
                  //   dbg!(&state);
                  // }

                  // let html = match render(&request) {
                  //   Some(x) => dbg!(x),
                  //   None => panic!("should not be none"),
                  // };

                  // let right2 = html.as_ref().unwrap().payloads[0]
                  //   .output
                  //   .as_ref()
                  //   .unwrap()
                  //   .unwrap();
                  // dbg!(&right2);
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

              //   //
              //   // Returnable::Content(result) => match result {
              //   //   Ok(response) => {
              //   //     let right =
              //   //       serde_json::to_value(&response.1).unwrap();
              //   //     assert_eq!(
              //   //       left,
              //   //       right,
              //   //       "\n\n\x1b[31mERROR: {}\x1b[0m\n{}",
              //   //       &test_json.description,
              //   //       test_file_path.path().display()
              //   //     );
              //   //     assert_eq!(
              //   //       &test_json.remainder,
              //   //       response.0.fragment(),
              //   //       "\n\n\x1b[31mERROR: {}\n{}\x1b[0m\n\n",
              //   //       "Got wrong remainder",
              //   //       test_file_path.path().display()
              //   //     );
              //   //   }
              //   //   Err(e) => {
              //   //     panic!(
              //   //       "\n\n\x1b[31mERROR: {}\n{}\n\n{:?}\x1b[0m\n\n",
              //   //       &test_json.description,
              //   //       test_file_path.path().display(),
              //   //       e
              //   //     );
              //   //   }
              //   // },
              //   //
              //   TestFixtureStatus::Err(intentional_error) => {
              //     // assert!(
              //     //   return_payload.is_err(),
              //     //   "\n\n\x1b[31mERROR: Should have failed but didn't:\n{}\n{}\x1b[0m\n\n",
              //     //   &test_json.description,
              //     //   test_file_path.path().display()
              //     // );
              //   }
              //   TestFixtureStatus::Todo(_) => {
              //     println!(
              //       "### TODO: {}",
              //       test_file_path.path().display()
              //     );
              //   }

              //   //
              //   // Returnable::Content(result) => match result {
              //   //   Ok(response) => {
              //   //     let right =
              //   //       serde_json::to_value(&response.1).unwrap();
              //   //     assert_eq!(
              //   //       left,
              //   //       right,
              //   //       "\n\n\x1b[31mERROR: {}\x1b[0m\n{}",
              //   //       &test_json.description,
              //   //       test_file_path.path().display()
              //   //     );
              //   //     assert_eq!(
              //   //       &test_json.remainder,
              //   //       response.0.fragment(),
              //   //       "\n\n\x1b[31mERROR: {}\n{}\x1b[0m\n\n",
              //   //       "Got wrong remainder",
              //   //       test_file_path.path().display()
              //   //     );
              //   //   }
              //   //   Err(e) => {
              //   //     panic!(
              //   //       "\n\n\x1b[31mERROR: {}\n{}\n\n{:?}\x1b[0m\n\n",
              //   //       &test_json.description,
              //   //       test_file_path.path().display(),
              //   //       e
              //   //     );
              //   //   }
              //   // },
              //   //
              //   TestFixtureStatus::Err(intentional_error) => {
              //     // assert!(
              //     //   return_payload.is_err(),
              //     //   "\n\n\x1b[31mERROR: Should have failed but didn't:\n{}\n{}\x1b[0m\n\n",
              //     //   &test_json.description,
              //     //   test_file_path.path().display()
              //     // );
              //   }
              //   TestFixtureStatus::Todo(_) => {
              //     println!(
              //       "### TODO: {}",
              //       test_file_path.path().display()
              //     );
              //   }

              //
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

  // use crate::content::Content;
  // use crate::shorthand::code::code_shorthand;
  // use crate::shorthand::emphasis::emphasis_shorthand;
  // use crate::shorthand::emphasis::text::emphasis_shorthand_text;
  // use crate::shorthand::footnote::footnote_shorthand;
  // use crate::shorthand::footnote::text::footnote_shorthand_text;
  // use crate::shorthand::footnote_return::footnote_return_shorthand;
  // use crate::shorthand::footnote_return::text::footnote_return_shorthand_text;
  // use crate::shorthand::mark::mark_shorthand;
  // use crate::shorthand::mark::text::mark_shorthand_text;
  // use crate::shorthand::strike::strike_shorthand;
  // use crate::shorthand::strike::text::strike_shorthand_text;
  // use crate::shorthand::strong::strong_shorthand;
  // use crate::shorthand::strong::text::strong_shorthand_text;
  // use crate::shorthand::underline::text::underline_shorthand_text;
  // use crate::shorthand::underline::underline_shorthand;
  // use crate::test_runner::test_map::Returnable;
  // use crate::test_runner::test_map::{Callable, test_map};
  // use crate::{Input, content_parts};
  // use crate::{content::test_text_span, metadata::Metadata};
  // use nom::{IResult, Parser};
  // use pretty_assertions::assert_eq;
  // use rstest::rstest;
  // use std::collections::BTreeMap;
  // use std::fs;
  // use std::{ffi::OsStr, path::PathBuf};
  // use walkdir::WalkDir;

  //#[test]
  //fn test_function_runner() {
  //  let mut test_count = 1;
  //  let f_map = test_map().unwrap();
  //  // let mut f_map: BTreeMap<String, Callable> = BTreeMap::new();
  //  // f_map.insert(
  //  //   "code_shorthand".to_string(),
  //  //   Callable::Shorthand(code_shorthand),
  //  // );
  //  // f_map.insert(
  //  //   "strong_shorthand".to_string(),
  //  //   Callable::Shorthand(strong_shorthand),
  //  // );
  //  let mut test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  //  test_dir.push("../website/content/tests/fixtures/");
  //  //.push("../website/content/tests/fixtures/code_shorthand");
  //  for f in WalkDir::new(test_dir)
  //    .into_iter()
  //    .filter_map(|e| e.ok())
  //    .filter(|e| e.path().is_file())
  //    .filter(|e| {
  //      e.path().extension().unwrap_or(OsStr::new("")) == "json"
  //    })
  //  {
  //    //
  //    let raw_file = &fs::read_to_string(f.path()).unwrap();
  //    match serde_json::from_str::<TestFixture>(&raw_file) {
  //      Ok(test_json) => {
  //        // println!(
  //        //   "{}: {} - {}",
  //        //   test_count, &test_json.r#type, &test_json.description
  //        // );
  //        test_count += 1;
  //        let test_input =
  //          Input::new_extra(&test_json.given, vec![]);
  //        if let Some(container) = f_map.get(&test_json.parser) {
  //          let function_result = match container {
  //            Callable::Shorthand(fx) => {
  //              let x = fx.clone().parse(test_input);
  //              Returnable::Shorthand(x)
  //            }
  //            _ => Returnable::None,
  //          };
  //          //   let function_result = runner.parse(test_input);
  //          //   match test_json.status {
  //          //     TestFixtureStatus::Ok(left) => {
  //          //       match function_result {
  //          //         Ok(response) => {
  //          //           let right =
  //          //             serde_json::to_value(&response.1).unwrap();
  //          //           assert_eq!(
  //          //             left,
  //          //             right,
  //          //             "\n\n\x1b[31mERROR: {}\x1b[0m\n{}",
  //          //             &test_json.description,
  //          //             f.path().display()
  //          //           );
  //          //           assert_eq!(
  //          //             &test_json.remainder,
  //          //             response.0.fragment(),
  //          //             "\n\n\x1b[31mERROR: {}\n{}\x1b[0m\n\n",
  //          //             "Got wrong remainder",
  //          //             f.path().display()
  //          //           );
  //          //         }
  //          //         Err(e) => {
  //          //           panic!(
  //          //             "\n\n\x1b[31mERROR: {}\n{}\n\n{:?}\x1b[0m\n\n",
  //          //             &test_json.description,
  //          //             f.path().display(),
  //          //             e
  //          //           );
  //          //         }
  //          //       }
  //          //     }
  //          //     TestFixtureStatus::Err(intentional_error) => {
  //          //       assert!(
  //          //         function_result.is_err(),
  //          //         "\n\n\x1b[31mERROR: Should have failed but didn't:\n{}\n{}\x1b[0m\n\n",
  //          //         &test_json.description,
  //          //         f.path().display()
  //          //       );
  //          //     }
  //          //     TestFixtureStatus::Todo(_) => {
  //          //       println!("### TODO: {}", f.path().display());
  //          //     }
  //          //   };
  //          //
  //        } else {
  //          println!("Throw error here when ready");
  //          // panic!(
  //          //   "\n\n\x1b[31mERROR IN TEST FUNCTION RUNNER\nCount not find fn_map key:\n{}\x1b[0m\n\n",
  //          //   test_json.r#type
  //          // );
  //        }
  //        //
  //      }
  //      Err(e) => {
  //        panic!(
  //          "\n\n\x1b[31mERROR: {}\n\n{:?}\x1b[0m\n\n",
  //          f.path().display(),
  //          e
  //        );
  //      }
  //    }
  //  }

  // let mut fn_map: BTreeMap<
  //   String,
  //   fn(Input) -> IResult<Input, Content>,
  // > = BTreeMap::new();
  // fn_map.insert("code_shorthand".to_string(), code_shorthand);
  // fn_map.insert(
  //   "strong_shorthand_text".to_string(),
  //   strong_shorthand_text,
  // );
  // fn_map.insert(
  //   "underline_shorthand_text".to_string(),
  //   underline_shorthand_text,
  // );
  // fn_map.insert(
  //   "strike_shorthand_text".to_string(),
  //   strike_shorthand_text,
  // );
  // fn_map.insert(
  //   "footnote_shorthand_text".to_string(),
  //   footnote_shorthand_text,
  // );
  // fn_map.insert(
  //   "footnote_return_shorthand_text".to_string(),
  //   footnote_return_shorthand_text,
  // );
  // fn_map.insert(
  //   "emphasis_shorthand_text".to_string(),
  //   emphasis_shorthand_text,
  // );
  // fn_map.insert(
  //   "mark_shorthand_text".to_string(),
  //   mark_shorthand_text,
  // );
  // fn_map
  //   .insert("emphasis_shorthand".to_string(), emphasis_shorthand);
  // fn_map
  //   .insert("footnote_shorthand".to_string(), footnote_shorthand);
  // fn_map.insert(
  //   "footnote_return_shorthand".to_string(),
  //   footnote_return_shorthand,
  // );
  // fn_map.insert("strike_shorthand".to_string(), strike_shorthand);
  // fn_map.insert(
  //   "strike_shorthand_text".to_string(),
  //   strike_shorthand_text,
  // );
  // fn_map.insert("strong_shorthand".to_string(), strong_shorthand);
  // fn_map.insert("mark_shorthand".to_string(), mark_shorthand);
  // fn_map.insert(
  //   "underline_shorthand".to_string(),
  //   underline_shorthand,
  // );

  //let mut test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  //test_dir.push("../website/content/tests/fixtures/");
  ////.push("../website/content/tests/fixtures/code_shorthand");
  //for f in WalkDir::new(test_dir)
  //  .into_iter()
  //  .filter_map(|e| e.ok())
  //  .filter(|e| e.path().is_file())
  //  .filter(|e| {
  //    e.path().extension().unwrap_or(OsStr::new("")) == "json"
  //  })
  //{
  //  //
  //  let raw_file = &fs::read_to_string(f.path()).unwrap();
  //  match serde_json::from_str::<TestFixture>(&raw_file) {
  //    Ok(test_json) => {
  //      println!(
  //        "{}: {} - {}",
  //        test_count, &test_json.r#type, &test_json.description
  //      );
  //      test_count += 1;
  //      let test_input =
  //        Input::new_extra(&test_json.given, vec![]);
  //      if let Some(mut runner) = fn_map.get(&test_json.r#type) {
  //        let function_result = runner.parse(test_input);
  //        match test_json.status {
  //          TestFixtureStatus::Ok(left) => {
  //            match function_result {
  //              Ok(response) => {
  //                let right =
  //                  serde_json::to_value(&response.1).unwrap();
  //                assert_eq!(
  //                  left,
  //                  right,
  //                  "\n\n\x1b[31mERROR: {}\x1b[0m\n{}",
  //                  &test_json.description,
  //                  f.path().display()
  //                );
  //                assert_eq!(
  //                  &test_json.remainder,
  //                  response.0.fragment(),
  //                  "\n\n\x1b[31mERROR: {}\n{}\x1b[0m\n\n",
  //                  "Got wrong remainder",
  //                  f.path().display()
  //                );
  //              }
  //              Err(e) => {
  //                panic!(
  //                  "\n\n\x1b[31mERROR: {}\n{}\n\n{:?}\x1b[0m\n\n",
  //                  &test_json.description,
  //                  f.path().display(),
  //                  e
  //                );
  //              }
  //            }
  //          }
  //          TestFixtureStatus::Err(intentional_error) => {
  //            assert!(
  //              function_result.is_err(),
  //              "\n\n\x1b[31mERROR: Should have failed but didn't:\n{}\n{}\x1b[0m\n\n",
  //              &test_json.description,
  //              f.path().display()
  //            );
  //          }
  //          TestFixtureStatus::Todo(_) => {
  //            println!("### TODO: {}", f.path().display());
  //          }
  //        };
  //      } else {
  //        panic!(
  //          "\n\n\x1b[31mERROR IN TEST FUNCTION RUNNER\nCount not find fn_map key:\n{}\x1b[0m\n\n",
  //          test_json.r#type
  //        );
  //      }
  //      //
  //    }
  //    Err(e) => {
  //      panic!(
  //        "\n\n\x1b[31mERROR: {}\n\n{:?}\x1b[0m\n\n",
  //        f.path().display(),
  //        e
  //      );
  //    }
  //  }

  //  }

  //
  //  }
}
