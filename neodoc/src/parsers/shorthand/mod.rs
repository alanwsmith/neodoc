pub mod code;
pub mod emphasis;
pub mod footnote;
pub mod footnote_target;
pub mod image;
pub mod link;
pub mod mark;
pub mod strike;
pub mod strong;
pub mod underline;

use emphasis::*;
use footnote::*;
use footnote_target::*;
use image::*;
use link::*;
use mark::*;
use strike::*;
use strong::*;
use underline::*;

use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::shorthand::code::code_shorthand;
use nom::branch::alt;
use nom::{IResult, Parser};

pub fn shorthand(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("shorthand");
  let (input, payload) = alt((
    code_shorthand,
    link_shorthand,
    emphasis_shorthand,
    footnote_shorthand,
    footnote_target_shorthand,
    image_shorthand,
    mark_shorthand,
    strike_shorthand,
    strong_shorthand,
    underline_shorthand,
  ))
  .parse(input)?;
  Ok((input, payload))
}
