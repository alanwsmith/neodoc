// TODO: See if this can be deprecated to a
// generic one that covers new lines in
// an optional way

use crate::Input;
use nom::{
  IResult, Parser,
  bytes::tag,
  character::complete::{line_ending, space1},
  combinator::{not, peek},
  sequence::pair,
};

pub fn whitespace_without_newline_before_close_tag<'a>(
  mut input: Input<'a>,
  target: &'a str,
) -> IResult<Input<'a>, Input<'a>> {
  input
    .extra
    .push("whitespace_without_newline_before_close_tag");
  let (input, _) = space1.parse(input)?;
  let (input, _) = not(line_ending).parse(input)?;
  let (input, _) =
    peek(pair(tag(target), tag(target))).parse(input)?;
  Ok((input, Input::new_extra(" ", vec![])))
}
