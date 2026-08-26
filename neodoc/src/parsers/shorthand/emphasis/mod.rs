use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::shorthand::strong::strong_shorthand;
use crate::parsers::support::content::colon_not_followed_by_space;
use crate::parsers::support::content::escaped_colon;
use crate::parsers::support::*;
use nom::branch::alt;
use nom::bytes::complete::is_not;
use nom::bytes::complete::tag;
use nom::character::complete::space0;
use nom::combinator::not;
use nom::combinator::opt;
use nom::multi::many0;
use nom::multi::many1;
use nom::sequence::pair;
use nom::{IResult, Parser};

// TESTS TODO
// [x] whitespace before metadata pipe
// [x] whitespace after metadata pipe
// [x] whitespace after attr key
//
// [] escaped colon in text
// [] escaped pipe in text
// [] nested shorthands
// [] escaped characters in attr
// [] escaped characters in flag

pub fn emphasis(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("emphasis_shorthand");
  let (input, _) = pair(tag(";"), tag(";")).parse(input)?;
  let (input, _) = space0.parse(input)?;
  let (input, _) = opt(single_newline_trim).parse(input)?;
  let (input, payload) = many0(alt((
    emphasis_shorthand_text,
    escaped_backslash,
    escaped_pipe,
    all_escaped_shorthand_tokens_as_content,
    strong_shorthand,
  )))
  .parse(input)?;
  let (input, metadata) = emphasis_metadata.parse(input)?;
  let (input, _) = pair(tag(";"), tag(";")).parse(input)?;
  let flags = metadata
    .clone()
    .into_iter()
    .filter(|md| matches!(md, Content::Flag { .. }))
    .collect();
  let attrs = metadata
    .into_iter()
    .filter(|md| matches!(md, Content::Attr { .. }))
    .collect();
  Ok((
    input,
    Content::Span {
      attrs,
      container: "content".to_string(),
      flags,
      payload,
      subtype: "emphasis".to_string(),
      template: "default".to_string(),
      r#type: "shorthand".to_string(),
    },
  ))
}

pub fn emphasis_metadata(
  mut input: Input
) -> IResult<Input, Vec<Content>> {
  input.extra.push("emphasis_metadata");
  // REMINDER: The ordering of attr in front
  // of flag is required for proper functioning
  let (input, metadata) =
    many0(alt((emphasis_attr, emphasis_flag))).parse(input)?;
  Ok((input, metadata))
}

pub fn emphasis_attr(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("emphasis_attr");
  let (input, _) = tag("|").parse(input)?;
  let (input, _) = opt({
    |src| whitespace_not_before_pipe_or_close_tag(src, ";")
  })
  .parse(input)?;
  let (input, key) = is_not(" :|;\n\r\t\\").parse(input)?;
  let (input, _) = tag(":").parse(input)?;
  let (input, _) =
    { |src| whitespace_not_before_pipe_or_close_tag(src, ";") }
      .parse(input)?;
  let (input, payload) = many1(alt((
    emphasis_shorthand_text,
    all_escaped_shorthand_tokens_as_content,
  )))
  .parse(input)?;
  Ok((
    input,
    Content::Attr {
      key: key.to_string(),
      payload,
    },
  ))
}

pub fn emphasis_flag(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("emphasis_flag");
  let (input, _) = tag("|").parse(input)?;
  let (input, _) = opt({
    |src| whitespace_not_before_pipe_or_close_tag(src, ";")
  })
  .parse(input)?;
  let (input, mut payload) =
    emphasis_flag_first_word.parse(input)?;
  let (input, mut other_words) =
    many0(emphasis_shorthand_text).parse(input)?;
  payload.append(&mut other_words);
  Ok((input, Content::Flag { payload }))
}

pub fn emphasis_flag_first_word(
  mut input: Input
) -> IResult<Input, Vec<Content>> {
  input.extra.push("emphasis_flag_first_word");
  let (input, payload) = many1(alt((
    emphasis_shorthand_text,
    colon_not_followed_by_space,
    escaped_colon,
    all_escaped_shorthand_tokens_as_content,
  )))
  .parse(input)?;
  Ok((input, payload))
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
    opt(|src| whitespace_with_newline_before_pipe(src))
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
