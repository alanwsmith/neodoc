use crate::Input;
use nom::{
  IResult, Parser,
  character::complete::{line_ending, space0, space1},
  combinator::not,
  sequence::tuple,
};

pub fn space_not_before_empty_line(
  input: Input
) -> IResult<Input, Input> {
  let (input, _) = space1.parse(input)?;
  let (input, _) =
    not(tuple((line_ending, space0, line_ending))).parse(input)?;
  Ok((input, Input::new_extra(" ", vec![])))
}
