use crate::parsers::content::Content;
use crate::Input;
use nom::bytes::complete::tag;
use nom::{IResult, Parser};

pub fn escaped_backslash(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("escaped_backslash");
  let (input, _) = tag("\\\\").parse(input)?;
  Ok((
    input,
    Content::Text {
      container: "content".to_string(),
      payload: "\\".to_string(),
      subtype: "escaped".to_string(),
      template: "default".to_string(),
      r#type: "text".to_string(),
    },
  ))
}
