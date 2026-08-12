// DO NOTE EDIT THIS FILE DIRECTLY
// It's generated from neodoc/code_maker/src/main.rs

use crate::Input;
use crate::content::Content;
use nom::{IResult, Parser, bytes::complete::tag, combinator::not, branch::alt, sequence::preceded};


== for token in tokens
pub fn escaped_[@ token.key @](input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("[@ token.character @]")).parse(input)?;
  Ok((input, result))
}

== endfor

