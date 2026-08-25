use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::support::*;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::space0;
use nom::combinator::not;
use nom::combinator::opt;
use nom::multi::many0;
use nom::multi::many1;
use nom::sequence::pair;
use nom::{IResult, Parser};

// TODO: Test for escaped colon in text
//
// TODO: Test for escaped pipe in text

pub fn emphasis(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("emphasis_shorthand");
  let (input, _) = pair(tag(";"), tag(";")).parse(input)?;
  let (input, _) = space0.parse(input)?;
  let (input, _) = opt(single_newline_trim).parse(input)?;
  let (input, payload) = many0(alt((
    emphasis_shorthand_text,
    escaped_backslash,
    all_escaped_shorthand_tokens_as_content,
  )))
  .parse(input)?;
  let (input, metadata) = emphasis_metadata.parse(input)?;
  let (input, _) = pair(tag(";"), tag(";")).parse(input)?;
  let flags = metadata
    .into_iter()
    .filter(|md| matches!(md, Content::Flag { .. }))
    .collect();

  Ok((
    input,
    Content::Span {
      attrs: vec![],
      r#type: "shorthand".to_string(),
      container: "content".to_string(),
      payload,
      flags,
      subtype: "emphasis".to_string(),
      template: "default".to_string(),
    },
  ))
}

pub fn emphasis_metadata(
  mut input: Input
) -> IResult<Input, Vec<Content>> {
  input.extra.push("emphasis_metadata");
  let (input, metadata) = many0(emphasis_flag).parse(input)?;
  Ok((input, metadata))
}

pub fn emphasis_flag(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("emphasis_flag");
  let (input, _) = tag("|").parse(input)?;
  let (input, payload) =
    many1(emphasis_shorthand_text).parse(input)?;
  Ok((input, Content::Flag { payload }))
}

pub fn emphasis_shorthand_text(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("emphasis_shorthand_text");
  let (input, _) = not(pair(tag(";"), tag(";"))).parse(input)?;
  let (input, snippets) = many1(alt((
    single_astrisk,
    single_at_symbol,
    single_backtick,
    single_caret,
    single_exclamation_point,
    single_greater_than,
    single_plus_sign,
    single_tilde,
    single_underscore,
    normal_text_characters,
    |src| whitespace_with_newline_not_before_close_tag(src, ";"),
    |src| whitespace_without_newline_not_before_close_tag(src, ";"),
  )))
  .parse(input)?;
  let (input, _) = opt(|src| {
    whitespace_without_newline_before_close_tag(src, ";")
  })
  .parse(input)?;
  let (input, _) =
    opt(|src| whitespace_with_newline_before_close_tag(src, ";"))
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
}
