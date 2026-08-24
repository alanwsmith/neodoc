#![allow(warnings)]
pub mod text;

use crate::Input;
use crate::parsers::content::Content;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::multi::many0;
use nom::sequence::pair;
use nom::{IResult, Parser};
use text::*;

pub fn named_span_shorthand(
  mut input: Input
) -> IResult<Input, Content> {
  let (input, _) = pair(tag("`"), tag("`")).parse(input)?;
  let (input, payload) = many0(named_span_text).parse(input)?;
  let (input, _) = pair(tag("`"), tag("`")).parse(input)?;
  Ok((
    input,
    Content::Shorthand {
      attrs: vec![],
      r#type: "named_span".to_string(),
      container: "content".to_string(),
      payload,
      flags: vec![],
      subtype: "span".to_string(),
      template: "default".to_string(),
    },
  ))
}
