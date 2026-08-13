// DO NOTE EDIT THIS FILE DIRECTLY
// It's generated from neodoc/code_maker/src/main.rs

use crate::Input;
use crate::content::Content;
use nom::{
  IResult, Parser, branch::alt, bytes::complete::tag,
  combinator::not, sequence::preceded,
};

pub fn escaped_shorthand_character(
  input: Input
) -> IResult<Input, Content> {
  let (input, character) = alt((
    escaped_exclamation_point,
    escaped_open_paren,
    escaped_close_paren,
    escaped_asterisk,
    escaped_plus_sign,
    escaped_semicolon,
    escaped_less_than,
    escaped_greater_than,
    escaped_at_symbol,
    escaped_caret,
    escaped_underscore,
    escaped_backtick,
    escaped_tilde,
  ))
  .parse(input)?;
  let content = Content::Text {
    content: character.to_string(),
    subType: "escaped".to_string(),
    template: "default".to_string(),
    r#type: "text".to_string(),
  };
  Ok((input, content))
}

pub fn escaped_exclamation_point(
  input: Input
) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("!")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_open_paren(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("(")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_close_paren(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag(")")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_asterisk(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("*")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_plus_sign(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("+")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_semicolon(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag(";")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_less_than(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("<")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_greater_than(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag(">")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_at_symbol(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("@")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_caret(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("^")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_underscore(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("_")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_backtick(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("`")).parse(input)?;
  Ok((input, result))
}

pub fn escaped_tilde(input: Input) -> IResult<Input, Input> {
  let (input, result) =
    preceded(tag("\\"), tag("~")).parse(input)?;
  Ok((input, result))
}
