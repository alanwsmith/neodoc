use crate::Input;
use nom::{
  IResult, Parser,
  bytes::complete::tag,
  character::complete::{line_ending, space1},
  combinator::{not, peek},
  sequence::{pair, preceded},
};

pub fn space_before_closing_tag<'a>(
  mut input: Input<'a>,
  target: &'a str,
) -> IResult<Input<'a>, Input<'a>> {
  input.extra.push("space_before_closing_tag");
  let (input, _) =
    preceded(space1, peek(pair(tag(target), tag(target))))
      .parse(input)?;
  Ok((input, Input::new_extra("", vec![])))
}
