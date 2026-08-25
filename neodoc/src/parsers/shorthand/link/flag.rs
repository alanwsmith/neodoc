use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::metadata::Metadata;
use nom::bytes::complete::is_not;
use nom::bytes::complete::tag;
use nom::multi::many1;
use nom::{IResult, Parser};

pub fn link_flag(mut input: Input) -> IResult<Input, Metadata> {
  input.extra.push("link_flag");
  let (input, _) = tag("|").parse(input)?;
  let (input, payload) = many1(link_flag_text).parse(input)?;
  dbg!(&payload);
  Ok((input, Metadata::Flag(payload)))
}

pub fn link_flag_text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("link_shorthand_text");
  let (input, payload) = is_not(">|").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: payload.to_string(),
      template: "default".to_string(),
      subtype: "normal".to_string(),
    },
  ))
}
