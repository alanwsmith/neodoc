pub mod escaped;
pub mod normal;

use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::text::escaped::escaped_text;
use crate::parsers::text::normal::normal_text;
use nom::branch::alt;
use nom::{IResult, Parser};

pub fn text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("text");
  let (input, payload) =
    alt((normal_text, escaped_text)).parse(input)?;
  Ok((input, payload))
}
