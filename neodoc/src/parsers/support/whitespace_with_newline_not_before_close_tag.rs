// TODO: See if this can be deprecated to a
// generic one that covers new lines in
// an optional way

use crate::Input;
use nom::{
  IResult, Parser,
  branch::alt,
  bytes::tag,
  character::complete::{line_ending, space0, space1},
  combinator::not,
  sequence::pair,
};

// Also not before metadata pipe
pub fn whitespace_with_newline_not_before_close_tag<'a>(
  mut input: Input<'a>,
  target: &'a str,
) -> IResult<Input<'a>, Input<'a>> {
  input
    .extra
    .push("whitespace_with_newline_not_before_close_tag");
  let (input, _) = alt((
    (space1, line_ending, space0),
    (space0, line_ending, space1),
    (space0, line_ending, space0),
  ))
  .parse(input)?;
  let (input, _) = not(line_ending).parse(input)?;
  let (input, _) = not(tag("|")).parse(input)?;
  let (input, _) =
    not(pair(tag(target), tag(target))).parse(input)?;
  Ok((input, Input::new_extra(" ", vec![])))
}
