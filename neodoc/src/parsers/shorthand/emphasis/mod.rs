use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::support::normal_text_characters::normal_text_characters;
use crate::parsers::support::single_newline_trim::single_newline_trim;
use crate::parsers::support::space_not_before_empty_line::space_not_before_empty_line;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::space0;
use nom::combinator::not;
use nom::multi::many0;
use nom::multi::many1;
use nom::sequence::pair;
use nom::{IResult, Parser};

pub fn emphasis(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("emphasis_shorthand");
  let (input, _) = pair(tag(";"), tag(";")).parse(input)?;
  let (input, _) = space0.parse(input)?;
  let (input, payload) =
    many0(emphasis_shorthand_text).parse(input)?;
  let (input, _) = pair(tag(";"), tag(";")).parse(input)?;
  Ok((
    input,
    Content::Span {
      attrs: vec![],
      r#type: "shorthand".to_string(),
      container: "content".to_string(),
      payload,
      flags: vec![],
      subtype: "emphasis".to_string(),
      template: "default".to_string(),
    },
  ))
}

pub fn emphasis_shorthand_text(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("emphasis_shorthand_text");
  let (input, _) = not(pair(tag(";"), tag(";"))).parse(input)?;

  let (input, snippets) = many1(alt((
    space_not_before_empty_line,
    normal_text_characters,
    single_newline_trim,
    // space_before_empty_line,
    // all_single_shorthand_tokens,
  )))
  .parse(input)?;
  let payload = snippets
    .iter()
    .map(|x| *x.fragment())
    .collect::<Vec<_>>()
    .join("");
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload,
      template: "default".to_string(),
      subtype: "normal".to_string(),
    },
  ))

  // let (input, payload) = is_not(";")
  //   .map(|x: Input| Content::Text {
  //     r#type: "text".to_string(),
  //     container: "content".to_string(),
  //     payload: x.to_string(),
  //     subtype: "normal".to_string(),
  //     template: "default".to_string(),
  //   })
  //   .parse(input)?;
  // Ok((input, payload))

  //
}
