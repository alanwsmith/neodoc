pub mod code;
pub mod emphasis;
pub mod mark;
pub mod strike;
pub mod strong;

use emphasis::*;
use mark::*;
use strike::*;
use strong::*;

use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::shorthand::code::code_shorthand;
use nom::branch::alt;
use nom::{IResult, Parser};

pub fn shorthand(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("shorthand");
  let (input, payload) = alt((
    emphasis_shorthand,
    mark_shorthand,
    strong_shorthand,
    strike_shorthand,
    code_shorthand,
  ))
  .parse(input)?;
  Ok((input, payload))
}
