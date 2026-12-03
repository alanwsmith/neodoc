use crate::Input;
use nom::{
  character::complete::{line_ending, space0},
  combinator::not,
  sequence::preceded,
  IResult, Parser,
};

pub fn single_newline_to_space(
  mut input: Input
) -> IResult<Input, Input> {
  input.extra.push("single_newline_to_space");
  let (input, _) = preceded(space0, line_ending).parse(input)?;
  let (input, _) = space0.parse(input)?;
  let (input, _) = not(line_ending).parse(input)?;
  Ok((input, Input::new_extra(" ", vec![])))
}
