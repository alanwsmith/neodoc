use crate::Input;
use crate::content::Content;
use crate::content_parts::escaped_character::*;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::{IResult, Parser};

pub fn escaped_content_deprecated(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("escaped_content");
  let (input, _) = tag("\\").parse(input)?;
  let (input, result) =
    alt((tag("`"), tag("|"), tag("\\"))).parse(input)?;
  Ok((
    input,
    Content::Text {
      content: result.to_string(),
      r#type: "text".to_string(),
      template: "escaped".to_string(),
    },
  ))
}

pub fn escaped_content(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("escaped_content");

  let (input, _) = tag("\\").parse(input)?;
  let (input, result) =
    alt((tag("`"), tag("|"), tag("\\"))).parse(input)?;
  Ok((
    input,
    Content::Text {
      content: result.to_string(),
      r#type: "text".to_string(),
      template: "escaped".to_string(),
    },
  ))
}
