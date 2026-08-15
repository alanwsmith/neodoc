///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

#![allow(warnings)]

use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::support_auto::all_escaped_shorthand_tokens_as_content::all_escaped_shorthand_tokens_as_content;
use crate::parsers::support::single_newline_to_space::single_newline_to_space;
use crate::parsers::support::space_before_empty_line::space_before_empty_line;
use crate::parsers::support::space_not_before_empty_line::space_not_before_empty_line;
use crate::parsers::support_auto::all_single_shorthand_tokens::all_single_shorthand_tokens;
use crate::templates::support_auto::normal_text_characters::normal_text_characters;
use nom::branch::alt;
use nom::bytes::complete::is_not;
use nom::bytes::complete::tag;
use nom::character::complete::{line_ending, space1};
use nom::multi::many1;
use nom::{IResult, Parser};

pub fn escaped_text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("escaped_text");
  let (input, payload) =
    all_escaped_shorthand_tokens_as_content.parse(input)?;
  Ok((input, payload))
}
