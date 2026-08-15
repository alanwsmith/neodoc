///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::support_auto::all_escaped_shorthand_tokens_as_content::all_escaped_shorthand_tokens_as_content;
use nom::{IResult, Parser};

pub fn escaped_text(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("escaped_text");
  let (input, payload) =
    all_escaped_shorthand_tokens_as_content.parse(input)?;
  Ok((input, payload))
}
