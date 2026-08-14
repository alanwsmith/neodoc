//MESSAGE1
//MESSAGE2

#![allow(warnings)]
use crate::Input;
use crate::characters::escaped_backslash_character::escaped_backslash_character;
use crate::characters::escaped_extra_character::escaped_extra_character;
use crate::characters::escaped_shorthand_character::escaped_shorthand_character;
use crate::characters::single_shorthand_character::single_shorthand_character;
use crate::parsers::content::Content;
use nom::branch::alt;
use nom::bytes::complete::is_not;
use nom::bytes::complete::tag;
use nom::combinator::not;
use nom::multi::many0;
use nom::multi::many1;
use nom::sequence::pair;
use nom::{IResult, Parser};

pub fn xxxshorthand_keyxxx_shorthand_text(
  mut input: Input
) -> IResult<Input, Content> {
  let (input, _) = not(pair(
    tag("xxxshorthand_open_tokenxxx"),
    tag("xxxshorthand_open_tokenxxx"),
  ))
  .parse(input)?;
  let (input, content) = is_not("xxxshorthand_close_tokenxxx")
    .map(|x: Input| Content::Text {
      category: "text".to_string(),
      container: "content".to_string(),
      content: x.to_string(),
      subCategory: "normal".to_string(),
      template: "default".to_string(),
    })
    .parse(input)?;
  Ok((input, content))
}
