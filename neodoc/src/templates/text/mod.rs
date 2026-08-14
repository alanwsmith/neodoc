use crate::Input;
use crate::content::Content;
use nom::bytes::complete::tag;
use nom::{IResult, Parser};

pub fn text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("text");
  let (input, _) = tag("TODO: DO THIS FOR REAL").parse(input)?;
  Ok((
    input,
    Content::Text {
      content: "".to_string(),
      template: "default".to_string(),
      subType: "normal".to_string(),
      r#type: "text".to_string(),
    },
  ))
}
