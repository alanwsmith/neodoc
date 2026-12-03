use crate::Input;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::combinator::not;
use nom::{IResult, Parser};

pub fn all_single_shorthand_tokens(
  mut input: Input
) -> IResult<Input, Input> {
  input.extra.push("all_sinle_shorthand_tokens");
  let (input, token) = alt((
    single_astrisk,
    single_at_symbol,
    single_backtick,
    single_caret,
    single_exclamation_point,
    single_greater_than,
    single_less_than,
    single_percent_sign,
    single_open_curly_bracket,
    single_close_curly_bracket,
    single_open_paren,
    single_close_paren,
    // single_plus_sign, // NOT Currently used
    single_semicolon,
    single_tilde,
    single_underscore,
  ))
  .parse(input)?;
  Ok((input, token))
}

pub fn single_close_paren(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag(")").parse(input)?;
  let (input, _) = not(tag(")")).parse(input)?;
  Ok((input, token))
}

pub fn single_open_paren(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("(").parse(input)?;
  let (input, _) = not(tag("(")).parse(input)?;
  Ok((input, token))
}

pub fn single_close_curly_bracket(
  input: Input
) -> IResult<Input, Input> {
  let (input, token) = tag("}").parse(input)?;
  let (input, _) = not(tag("}")).parse(input)?;
  Ok((input, token))
}

pub fn single_open_curly_bracket(
  input: Input
) -> IResult<Input, Input> {
  let (input, token) = tag("{").parse(input)?;
  let (input, _) = not(tag("{")).parse(input)?;
  Ok((input, token))
}

pub fn single_at_symbol(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("@").parse(input)?;
  let (input, _) = not(tag("@")).parse(input)?;
  Ok((input, token))
}

pub fn single_caret(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("^").parse(input)?;
  let (input, _) = not(tag("^")).parse(input)?;
  Ok((input, token))
}

pub fn single_exclamation_point(
  input: Input
) -> IResult<Input, Input> {
  let (input, token) = tag("!").parse(input)?;
  let (input, _) = not(tag("!")).parse(input)?;
  Ok((input, token))
}

pub fn single_astrisk(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("*").parse(input)?;
  let (input, _) = not(tag("*")).parse(input)?;
  Ok((input, token))
}

pub fn single_semicolon(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag(";").parse(input)?;
  let (input, _) = not(tag(";")).parse(input)?;
  Ok((input, token))
}

// pub fn single_plus_sign(input: Input) -> IResult<Input, Input> {
//   let (input, token) = tag("+").parse(input)?;
//   let (input, _) = not(tag("+")).parse(input)?;
//   Ok((input, token))
// }

pub fn single_percent_sign(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("%").parse(input)?;
  let (input, _) = not(tag("%")).parse(input)?;
  Ok((input, token))
}

pub fn single_greater_than(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag(">").parse(input)?;
  let (input, _) = not(tag(">")).parse(input)?;
  Ok((input, token))
}

pub fn single_less_than(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("<").parse(input)?;
  let (input, _) = not(tag("<")).parse(input)?;
  Ok((input, token))
}

pub fn single_backtick(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("`").parse(input)?;
  let (input, _) = not(tag("`")).parse(input)?;
  Ok((input, token))
}

pub fn single_tilde(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("~").parse(input)?;
  let (input, _) = not(tag("~")).parse(input)?;
  Ok((input, token))
}

pub fn single_underscore(input: Input) -> IResult<Input, Input> {
  let (input, token) = tag("_").parse(input)?;
  let (input, _) = not(tag("_")).parse(input)?;
  Ok((input, token))
}
