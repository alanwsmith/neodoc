use crate::Input;
use nom::{
  IResult, Parser,
  character::complete::{line_ending, space0, space1},
  combinator::not,
};

pub fn space_not_before_empty_line(
  mut input: Input
) -> IResult<Input, Input> {
  input.extra.push("space_not_before_empty_line");
  let (input, _) = space1.parse(input)?;
  let (input, _) = not((space0, line_ending)).parse(input)?;
  Ok((input, Input::new_extra(" ", vec![])))
}
