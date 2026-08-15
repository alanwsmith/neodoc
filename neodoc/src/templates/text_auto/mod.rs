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
use nom::branch::alt;
use nom::bytes::complete::is_not;
use nom::character::complete::{line_ending, space1};
use nom::multi::many1;
use nom::{IResult, Parser};

pub fn text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("text");
  let (input, snippets) = many1(alt((
    space_not_before_empty_line,
    is_not("@`~!^*()_<>;+ \n"),
    single_newline_to_space,
    space_before_empty_line,
    all_single_shorthand_tokens,
  )))
  .parse(input)?;
  let payload = snippets
    .iter()
    .map(|x| *x.fragment())
    .collect::<Vec<_>>()
    .join("");
  Ok((
    input,
    Content::Text {
      category: "text".to_string(),
      container: "content".to_string(),
      payload,
      template: "default".to_string(),
      subCategory: "normal".to_string(),
    },
  ))
}
