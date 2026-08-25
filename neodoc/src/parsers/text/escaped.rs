use crate::{Input, parsers::support::escaped_backslash};
use crate::parsers::content::Content;
use nom::branch::alt;
use crate::parsers::support::all_escaped_shorthand_tokens_as_content::all_escaped_shorthand_tokens_as_content;
use nom::{IResult, Parser};

pub fn escaped_text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("escaped_text");
  let (input, payload) = alt((
    all_escaped_shorthand_tokens_as_content,
    escaped_backslash,
  ))
  .parse(input)?;
  Ok((input, payload))
}
