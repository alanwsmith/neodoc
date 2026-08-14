///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

#![allow(warnings)]

use crate::parsers::content::Content;
use crate::parsers::text::text;
use crate::{Input, content};
use anyhow::{Result, anyhow};
use nom::{IResult, Parser};
use serde_json::Value;
use std::collections::BTreeMap;

//xxx == for shorthand in shorthands
//xxx use crate::parsers::shorthand::xxxshorthand_keyxxx::text::xxxshorthand_keyxxx_shorthand_text;
//xxx use crate::parsers::shorthand::xxxshorthand_keyxxx::xxxshorthand_keyxxx_shorthand;
//xxx == endfor

#[derive(Debug)]
pub enum Callable {
  Content(fn(Input) -> IResult<Input, Content>),
}

#[derive(Debug)]
pub struct Returnable<'a> {
  content: Option<IResult<Input<'a>, Content>>,
}

impl<'a> Returnable<'_> {
  pub fn content(
    content: IResult<Input<'a>, Content>
  ) -> Returnable {
    Returnable {
      content: Some(content),
    }
  }

  pub fn is_err(&self) -> bool {
    if let Some(result) = &self.content {
      return result.is_err();
    }
    true
  }

  pub fn json(&self) -> Result<Value> {
    if let Some(result) = &self.content {
      return Ok(
        serde_json::to_value(result.clone().unwrap().1).unwrap(),
      );
    }
    Err(anyhow!("Could not get result"))
  }

  pub fn remainder(&self) -> Result<String> {
    if let Some(result) = &self.content {
      return Ok(result.clone().unwrap().0.to_string());
    }
    Err(anyhow!("Could not unwrap remainder"))
  }
}

pub fn test_map() -> Result<BTreeMap<String, Callable>> {
  let mut test_map: BTreeMap<String, Callable> = BTreeMap::new();
  //xxx == for shorthand in shorthands
  //xxx test_map.insert(
  //xxx "xxxshorthand_keyxxx_shorthand".to_string(),
  //xxx  Callable::Content(xxxshorthand_keyxxx_shorthand),
  //xxx );
  //xxx test_map.insert(
  //xxx  "xxxshorthand_keyxxx_shorthand_text".to_string(),
  //xxx  Callable::Content(xxxshorthand_keyxxx_shorthand_text),
  //xxx );
  //xxx == endfor

  test_map.insert("text".to_string(), Callable::Content(text));

  Ok(test_map)
}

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
// use crate::{Input, content_parts};
// use crate::{content::test_text_span, metadata::Metadata};
// use pretty_assertions::assert_eq;
// use rstest::rstest;
// use serde::Deserialize;
// use serde_json::Value;
// use std::fs;
// use std::{ffi::OsStr, path::PathBuf};
// use walkdir::WalkDir;
