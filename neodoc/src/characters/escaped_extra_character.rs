// DO NOTE EDIT THIS FILE DIRECTLY
// It's generated from neodoc/code_maker/src/main.rs

use crate::Input;
use crate::content::Content;
use nom::{
  IResult, Parser, branch::alt, bytes::complete::tag,
  sequence::preceded,
};

pub fn escaped_extra_character(
  input: Input
) -> IResult<Input, Content> {
  let (input, result) =
    alt((escaped_colon, escaped_pipe)).parse(input)?;
  Ok((input, result))
}

pub fn escaped_colon(input: Input) -> IResult<Input, Content> {
  let (input, character) =
    preceded(tag("\\"), tag(":")).parse(input)?;
  Ok((
    input,
    Content::Text {
      content: character.to_string(),
      subType: "escaped".to_string(),
      template: "default".to_string(),
      r#type: "text".to_string(),
    },
  ))
}
pub fn escaped_pipe(input: Input) -> IResult<Input, Content> {
  let (input, character) =
    preceded(tag("\\"), tag("|")).parse(input)?;
  Ok((
    input,
    Content::Text {
      content: character.to_string(),
      subType: "escaped".to_string(),
      template: "default".to_string(),
      r#type: "text".to_string(),
    },
  ))
}
