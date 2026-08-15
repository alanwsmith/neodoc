///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

#![allow(warnings)]

use crate::parsers::block_auto::block;
use crate::parsers::container::Container;
use crate::parsers::content::Content;
use crate::parsers::section::section;
use crate::parsers::sections::sections;
use crate::parsers::text_auto::normal::normal_text;
use crate::parsers::text_auto::text;
use crate::report::report;
use crate::{Input, content};
use anyhow::{Error, Result, anyhow};
use nom::{IResult, Parser};
use serde_json::Value;
use std::collections::BTreeMap;

//xxx == for shorthand in shorthands
//xxx use crate::parsers::shorthand_auto::xxxshorthand_keyxxx::text::xxxshorthand_keyxxx_shorthand_text;
//xxx use crate::parsers::shorthand_auto::xxxshorthand_keyxxx::xxxshorthand_keyxxx_shorthand;
//xxx == endfor

#[derive(Debug)]
pub enum Callable {
  Content(fn(Input) -> IResult<Input, Content>),
  Container(fn(Input) -> IResult<Input, Container>),
}

#[derive(Debug)]
pub struct Returnable<'a> {
  content: Option<IResult<Input<'a>, Content>>,
  container: Option<IResult<Input<'a>, Container>>,
}

impl<'a> Returnable<'_> {
  pub fn content(
    content: IResult<Input<'a>, Content>
  ) -> Returnable {
    Returnable {
      container: None,
      content: Some(content),
    }
  }

  pub fn container(
    container: IResult<Input<'a>, Container>
  ) -> Returnable {
    Returnable {
      content: None,
      container: Some(container),
    }
  }

  pub fn is_err(&self) -> bool {
    if let Some(result) = &self.content {
      return result.is_err();
    }
    if let Some(result) = &self.container {
      return result.is_err();
    }
    true
  }

  pub fn error(&self) -> Error {
    if let Some(result) = &self.content {
      let e = result.clone().unwrap_err();
      report(e);
    }
    if let Some(result) = &self.container {
      let e = result.clone().unwrap_err();
      report(e);
    }
    anyhow!("Didn't get a proper error")
  }

  pub fn json(&self) -> Result<Value> {
    if let Some(result) = &self.content {
      return Ok(
        serde_json::to_value(result.clone().unwrap().1).unwrap(),
      );
    }
    if let Some(result) = &self.container {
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
    if let Some(result) = &self.container {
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
  test_map.insert(
    "normal_text".to_string(),
    Callable::Content(normal_text),
  );

  test_map.insert("block".to_string(), Callable::Container(block));
  test_map
    .insert("section".to_string(), Callable::Container(section));
  test_map
    .insert("sections".to_string(), Callable::Container(sections));

  Ok(test_map)
}
