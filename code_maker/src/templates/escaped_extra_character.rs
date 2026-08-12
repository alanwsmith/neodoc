// DO NOTE EDIT THIS FILE DIRECTLY
// It's generated from neodoc/code_maker/src/main.rs

use crate::Input;
use crate::content::Content;
use nom::{IResult, Parser, bytes::complete::tag, combinator::not, branch::alt, sequence::preceded};

pub fn escaped_extra_character(input: Input) -> IResult<Input, Content> {
  let (input, result) = alt((
== for token in tokens
escaped_[@ token.key @],
== endfor
)).parse(input)?;
  Ok((input, result))
}

== for token in tokens
pub fn escaped_[@ token.key @](input: Input) -> IResult<Input, Content> {
  let (input, character) =
    preceded(tag("\\"), tag("[@ token.character @]")).parse(input)?;
  Ok((input, Content::Text {
    content: character.to_string(),
    subType: "escaped".to_string(),
    template: "default".to_string(),
    r#type: "text".to_string()
  }))
}
== endfor

