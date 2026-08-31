// DO NOTE EDIT THIS FILE DIRECTLY
// It's generated from neodoc/code_maker/src/main.rs

use crate::Input;
use crate::content::Content;
use nom::{
  IResult, Parser, bytes::complete::tag, sequence::preceded,
};

pub fn escaped_backslash_character(
  input: Input
) -> IResult<Input, Content> {
  let (input, character) =
    preceded(tag("\\"), tag("\\")).parse(input)?;
  Ok((
    input,
    Content::Text {
      content: character.to_string(),
      subtype: "escaped".to_string(),
      template: "default".to_string(),
      r#type: "text".to_string(),
    },
  ))
}

