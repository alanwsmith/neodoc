// DO NOTE EDIT THIS FILE DIRECTLY
// It's generated from neodoc/code_maker/src/main.rs

use crate::Input;
use crate::content::Content;
use nom::{
  IResult, Parser, branch::alt, bytes::complete::tag,
  combinator::not,
};

pub fn single_shorthand_character(
  input: Input
) -> IResult<Input, Content> {
  let (input, character) = alt((
    single_exclamation_point,
    single_open_paren,
    single_close_paren,
    single_asterisk,
    single_plus_sign,
    single_semicolon,
    single_less_than,
    single_greater_than,
    single_at_symbol,
    single_caret,
    single_underscore,
    single_backtick,
    single_tilde,
  ))
  .parse(input)?;
  let content = Content::Text {
    content: character.to_string(),
    subType: "normal".to_string(),
    template: "default".to_string(),
    r#type: "text".to_string(),
  };
  Ok((input, content))
}

pub fn single_exclamation_point(
  input: Input
) -> IResult<Input, Input> {
  let (input, result) = tag("!").parse(input)?;
  let (input, _) = not(tag("!")).parse(input)?;
  Ok((input, result))
}

pub fn single_open_paren(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("(").parse(input)?;
  let (input, _) = not(tag("(")).parse(input)?;
  Ok((input, result))
}

pub fn single_close_paren(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag(")").parse(input)?;
  let (input, _) = not(tag(")")).parse(input)?;
  Ok((input, result))
}

pub fn single_asterisk(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("*").parse(input)?;
  let (input, _) = not(tag("*")).parse(input)?;
  Ok((input, result))
}

pub fn single_plus_sign(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("+").parse(input)?;
  let (input, _) = not(tag("+")).parse(input)?;
  Ok((input, result))
}

pub fn single_semicolon(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag(";").parse(input)?;
  let (input, _) = not(tag(";")).parse(input)?;
  Ok((input, result))
}

pub fn single_less_than(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("<").parse(input)?;
  let (input, _) = not(tag("<")).parse(input)?;
  Ok((input, result))
}

pub fn single_greater_than(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag(">").parse(input)?;
  let (input, _) = not(tag(">")).parse(input)?;
  Ok((input, result))
}

pub fn single_at_symbol(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("@").parse(input)?;
  let (input, _) = not(tag("@")).parse(input)?;
  Ok((input, result))
}

pub fn single_caret(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("^").parse(input)?;
  let (input, _) = not(tag("^")).parse(input)?;
  Ok((input, result))
}

pub fn single_underscore(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("_").parse(input)?;
  let (input, _) = not(tag("_")).parse(input)?;
  Ok((input, result))
}

pub fn single_backtick(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("`").parse(input)?;
  let (input, _) = not(tag("`")).parse(input)?;
  Ok((input, result))
}

pub fn single_tilde(input: Input) -> IResult<Input, Input> {
  let (input, result) = tag("~").parse(input)?;
  let (input, _) = not(tag("~")).parse(input)?;
  Ok((input, result))
}
