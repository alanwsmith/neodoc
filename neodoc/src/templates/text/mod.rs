#![allow(warnings)]
use crate::Input;
use crate::content::Content;
use nom::bytes::complete::is_not;
use nom::character::complete::line_ending;
use nom::multi::many1;
use nom::{IResult, Parser};

pub fn text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("text");
  let (input, snippets) = many1(is_not("\n")).parse(input)?;
  let content = snippets
    .iter()
    .map(|x| *x.fragment())
    .collect::<Vec<_>>()
    .join("");
  Ok((
    input,
    Content::Text {
      content,
      template: "default".to_string(),
      subType: "normal".to_string(),
      r#type: "text".to_string(),
    },
  ))
}
