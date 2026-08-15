///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

use crate::Input;
use nom::bytes::is_not;
use nom::{IResult, Parser};

pub fn normal_text_characters(
  input: Input
) -> IResult<Input, Input> {
  let (input, token) = is_not(
    "[!- for token in tokens -!][@- token.character -@][!- endfor -!]"
  )
  .parse(input)?;
  Ok((input, token))
}
