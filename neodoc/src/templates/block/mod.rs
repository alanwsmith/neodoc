///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

#![allow(warnings)]
use crate::Input;
use crate::characters::basic::single_newline_to_space::single_newline_to_space;
use crate::characters::basic::space_before_empty_line::space_before_empty_line;
use crate::characters::basic::space_not_before_empty_line::space_not_before_empty_line;
use crate::parsers::container::Container;
use crate::parsers::content::text_auto::text;
use nom::branch::alt;
use nom::bytes::complete::{is_not, tag};
use nom::character::complete::{line_ending, space1};
use nom::multi::many1;
use nom::{IResult, Parser};

pub fn block(mut input: Input) -> IResult<Input, Container> {
  input.extra.push("block");
  let (input, payload) = many1(text).parse(input)?;
  Ok((
    input,
    Container::Block {
      category: "p".to_string(),
      container: "block".to_string(),
      payload,
      subCategory: "basic".to_string(),
      template: "default".to_string(),
    },
  ))
}
