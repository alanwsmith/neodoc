pub mod text;

use crate::parsers::content::Content;
use crate::Input;
use nom::bytes::complete::tag;
use nom::multi::many0;
use nom::sequence::pair;
use nom::{IResult, Parser};
use text::*;

pub fn underline_shorthand(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("underline_shorthand");
  let (input, _) = pair(tag("_"), tag("_")).parse(input)?;
  let (input, payload) =
    many0(underline_shorthand_text).parse(input)?;
  let (input, _) = pair(tag("_"), tag("_")).parse(input)?;
  Ok((
    input,
    Content::Span {
      attrs: vec![],
      r#type: "shorthand".to_string(),
      container: "content".to_string(),
      payload,
      flags: vec![],
      subtype: "underline".to_string(),
      template: "default".to_string(),
    },
  ))
}
