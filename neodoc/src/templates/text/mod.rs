use crate::Input;
use crate::content::Content;
use nom::bytes::complete::is_not;
use nom::{IResult, Parser};

pub fn text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("text");
  let (input, _) = is_not(" ").parse(input)?;
  Ok((
    input,
    Content::Text {
      content: "alfa".to_string(),
      template: "default".to_string(),
      subType: "normal".to_string(),
      r#type: "text".to_string(),
    },
  ))
}
