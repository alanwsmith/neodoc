#![allow(warnings)]

pub mod bound;

use crate::Input;
use crate::parsers::block_auto::block;
use crate::parsers::container::Container;
use crate::parsers::content::text_auto::text;
use crate::parsers::support::single_newline_to_space::single_newline_to_space;
use crate::parsers::support::space_before_empty_line::space_before_empty_line;
use crate::parsers::support::space_not_before_empty_line::space_not_before_empty_line;
use nom::branch::alt;
use nom::bytes::complete::{is_not, tag};
use nom::character::complete::{line_ending, space1};
use nom::multi::many1;
use nom::{IResult, Parser};

pub fn section(mut input: Input) -> IResult<Input, Container> {
  input.extra.push("section");
  let (input, _) = tag("-- p").parse(input)?;
  let (input, _) = line_ending.parse(input)?;
  let (input, _) = line_ending.parse(input)?;
  let (input, payload) = many1(block).parse(input)?;
  Ok((
    input,
    Container::Section {
      attrs: vec![],
      bound: bound::SectionBound::Full,
      category: "p".to_string(),
      container: "section".to_string(),
      payload,
      flags: vec![],
      subCategory: "basic".to_string(),
      template: "default".to_string(),
    },
  ))
}
