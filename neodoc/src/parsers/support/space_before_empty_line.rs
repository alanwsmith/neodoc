use crate::Input;
use nom::{
  character::complete::{line_ending, space0, space1},
  combinator::peek,
  IResult, Parser,
};

pub fn space_before_empty_line(
  mut input: Input
) -> IResult<Input, Input> {
  input.extra.push("space_before_empty_line");
  let (input, _) = space1.parse(input)?;
  let (input, _) =
    peek((line_ending, space0, line_ending)).parse(input)?;
  Ok((input, Input::new_extra("", vec![])))
}
