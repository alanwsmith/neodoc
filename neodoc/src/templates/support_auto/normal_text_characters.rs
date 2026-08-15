///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

use crate::Input;
use nom::bytes::complete::is_not;
use nom::bytes::complete::tag;
use nom::{IResult, Parser};

pub fn normal_text_characters(
  mut input: Input
) -> IResult<Input, Input> {
  input.extra.push("normal_text_characters");
  let (input, snippet) = is_not("@`~!^*()_<>;+ \n").parse(input)?;
  Ok((input, snippet))
}
