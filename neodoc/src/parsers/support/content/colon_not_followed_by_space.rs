use crate::parsers::content::Content;
use crate::Input;
use nom::bytes::complete::tag;
use nom::character::complete::multispace1;
use nom::combinator::not;
use nom::{IResult, Parser};

pub fn colon_not_followed_by_space(
  input: Input
) -> IResult<Input, Content> {
  let (input, token) = tag(":").parse(input)?;
  let (input, _) = not(multispace1).parse(input)?;
  Ok((
    input,
    Content::Text {
      container: "content".to_string(),
      payload: token.to_string(),
      subtype: "normal".to_string(),
      template: "default".to_string(),
      r#type: "text".to_string(),
    },
  ))
}
