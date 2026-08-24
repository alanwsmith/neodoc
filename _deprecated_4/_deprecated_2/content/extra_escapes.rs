// DO NOTE EDIT THIS FILE DIRECTLY
// It's generated from neodoc/code_maker/src/main.rs

use crate::Input;
use crate::content::Content;
use nom::{IResult, Parser, bytes::complete::tag, combinator::not, branch::alt, sequence::preceded};


pub fn escaped_exclamation_point(input: Input) -> IResult<Input, Input> {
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

