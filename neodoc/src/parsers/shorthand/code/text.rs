use crate::Input;
use crate::parsers::content::Content;
use nom::branch::alt;
use nom::bytes::complete::is_not;
use nom::bytes::complete::tag;
use nom::combinator::not;
use nom::multi::many0;
use nom::multi::many1;
use nom::sequence::pair;
use nom::{IResult, Parser};

pub fn emphasis_shorthand_text(
  mut input: Input
) -> IResult<Input, Content> {
  let (input, _) = not(pair(tag("`"), tag("`"))).parse(input)?;
  let (input, payload) = is_not("`")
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
