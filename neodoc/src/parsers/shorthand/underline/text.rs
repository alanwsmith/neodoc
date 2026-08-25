use crate::Input;
use crate::parsers::content::Content;
use nom::bytes::complete::is_not;
use nom::bytes::complete::tag;
use nom::combinator::not;
use nom::sequence::pair;
use nom::{IResult, Parser};

pub fn underline_shorthand_text(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("underline_shorthand_text");
  let (input, _) = not(pair(tag("_"), tag("_"))).parse(input)?;
  let (input, payload) = is_not("_")
    .map(|x: Input| Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: x.to_string(),
      subtype: "normal".to_string(),
      template: "default".to_string(),
    })
    .parse(input)?;
  Ok((input, payload))
}
