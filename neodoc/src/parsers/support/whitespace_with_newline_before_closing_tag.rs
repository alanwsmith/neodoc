// TODO: See if this can be deprecated to a
// generic one that covers new lines in
// an optional way

use crate::Input;
use nom::{
  IResult, Parser,
  branch::alt,
  bytes::complete::tag,
  character::complete::{line_ending, space0, space1},
  combinator::peek,
  sequence::pair,
};

pub fn whitespace_with_newline_before_close_tag<'a>(
  mut input: Input<'a>,
  target: &'a str,
) -> IResult<Input<'a>, Input<'a>> {
  input.extra.push("whitespace_with_newline_before_close_tag");
  let (input, _) = alt((
    (space1, line_ending, space0),
    (space0, line_ending, space1),
    (space0, line_ending, space0),
  ))
  .parse(input)?;
  let (input, _) =
    peek(pair(tag(target), tag(target))).parse(input)?;
  Ok((input, Input::new_extra("", vec![])))
}
