// DO NOTE EDIT THIS FILE DIRECTLY
// It's generated from neodoc/code_maker/src/main.rs

use crate::Input;
use crate::content::Content;
use nom::{IResult, Parser, bytes::complete::tag, combinator::not, branch::alt};


pub fn single_shorthand_character(input: Input) -> IResult<Input, Content> {
  let (input, character) = alt((
== for token in tokens
single_[@ token.name @],
== endfor
  )).parse(input)?;
  let content = Content::Text {
    content: character.to_string(),
    subType: "normal".to_string(),
    template: "default".to_string(),
    r#type: "text".to_string()
  };
  Ok((input, content))
}

== for token in tokens
pub fn single_[@ token.name @](input: Input) -> IResult<Input, Input> {
 let (input, result) = tag("[@ token.character @]").parse(input)?;
 let (input, _) = not(tag("[@ token.character @]")).parse(input)?;
    Ok((input, result))
}

== endfor
