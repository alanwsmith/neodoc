pub mod flag;
pub mod text;

use crate::Input;
use crate::parsers::content::Content;
use flag::link_flag;
use nom::bytes::complete::tag;
use nom::multi::many0;
use nom::sequence::pair;
use nom::{IResult, Parser};
use text::link_shorthand_text;

pub fn link_shorthand(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("link_shorthand");
  let (input, _) = pair(tag(">"), tag(">")).parse(input)?;
  let (input, payload) = many0(link_shorthand_text).parse(input)?;
  let (input, flags) = many0(link_flag).parse(input)?;
  let (input, _) = pair(tag(">"), tag(">")).parse(input)?;
  Ok((
    input,
    Content::Span {
      attrs: vec![],
      r#type: "shorthand".to_string(),
      container: "content".to_string(),
      payload,
      flags,
      subtype: "link".to_string(),
      template: "default".to_string(),
    },
  ))
}
