//MESSAGE1
//MESSAGE2

#![allow(warnings)]
pub mod text;

use crate::Input;
use crate::characters::escaped_backslash_character::escaped_backslash_character;
use crate::characters::escaped_extra_character::escaped_extra_character;
use crate::characters::escaped_shorthand_character::escaped_shorthand_character;
use crate::characters::single_shorthand_character::single_shorthand_character;
use crate::parsers::content::Content;
use nom::branch::alt;
use nom::bytes::complete::is_not;
use nom::bytes::complete::tag;
use nom::multi::many0;
use nom::sequence::pair;
use nom::{IResult, Parser};
use text::*;

pub fn xxxshorthand_keyxxx_shorthand(
  mut input: Input
) -> IResult<Input, Content> {
  let (input, _) = pair(
    tag("xxxshorthand_open_tokenxxx"),
    tag("xxxshorthand_open_tokenxxx"),
  )
  .parse(input)?;
  let (input, content) =
    many0(xxxshorthand_keyxxx_shorthand_text).parse(input)?;
  let (input, _) = pair(
    tag("xxxshorthand_close_tokenxxx"),
    tag("xxxshorthand_close_tokenxxx"),
  )
  .parse(input)?;
  Ok((
    input,
    Content::Shorthand {
      attrs: vec![],
      category: "shorthand".to_string(),
      container: "content".to_string(),
      content,
      flags: vec![],
      subCategory: "xxxshorthand_keyxxx".to_string(),
      template: "default".to_string(),
    },
  ))
}
