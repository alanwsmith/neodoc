///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

#![allow(warnings)]

pub mod escaped;
pub mod normal;

use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::support::single_newline_to_space::single_newline_to_space;
use crate::parsers::support::space_before_empty_line::space_before_empty_line;
use crate::parsers::support::space_not_before_empty_line::space_not_before_empty_line;
use crate::parsers::support_auto::all_single_shorthand_tokens::all_single_shorthand_tokens;
use crate::parsers::text_auto::escaped::escaped_text;
use crate::parsers::text_auto::normal::normal_text;
use nom::branch::alt;
use nom::bytes::complete::is_not;
use nom::character::complete::{line_ending, space1};
use nom::multi::many1;
use nom::{IResult, Parser};

pub fn text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("text");
  let (input, payload) =
    alt((normal_text, escaped_text)).parse(input)?;
  Ok((input, payload))
}
