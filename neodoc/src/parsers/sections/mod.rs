use crate::Input;
use crate::parsers::container::Container;
use crate::parsers::section::section;
use nom::multi::many1;
use nom::{IResult, Parser};

pub fn sections(mut input: Input) -> IResult<Input, Container> {
  input.extra.push("sections");
  let (input, payload) = many1(section).parse(input)?;
  Ok((
    input,
    Container::Sections {
      container: "sections".to_string(),
      r#type: "package".to_string(),
      subType: "normal".to_string(),
      payload,
      template: "default".to_string(),
    },
  ))
}
