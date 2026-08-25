pub mod text;

use crate::Input;
use crate::parsers::content::Content;
use nom::bytes::complete::tag;
use nom::multi::many0;
use nom::sequence::pair;
use nom::{IResult, Parser};
use text::code_shorthand_text;

pub fn code_shorthand(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("code_shorthand");
  let (input, _) = pair(tag("`"), tag("`")).parse(input)?;
  let (input, payload) = many0(code_shorthand_text).parse(input)?;
  let (input, _) = pair(tag("`"), tag("`")).parse(input)?;
  Ok((
    input,
    Content::Shorthand {
      attrs: vec![],
      r#type: "shorthand".to_string(),
      container: "content".to_string(),
      payload,
      flags: vec![],
      subtype: "code".to_string(),
      template: "default".to_string(),
    },
  ))
}
