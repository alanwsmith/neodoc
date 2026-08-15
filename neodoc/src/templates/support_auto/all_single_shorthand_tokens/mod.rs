///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

use crate::Input;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::combinator::not;
use nom::{IResult, Parser};

pub fn all_single_shorthand_tokens(
  input: Input
) -> IResult<Input, Input> {
  let (input, token) = alt((
    //xxx == for token in tokens
    //xxx single_[@ token.name @],
    //xxx == endfor
    //xxx /*
    tag("this-allows-the-template-to-have-auto-complete"),
    //xxx */
  ))
  .parse(input)?;

  /*
    let (input, token) = alt((
  //xxx == for token in tokens
  //xxx tag("[@ token.name @]"),
  //xxx == endfor
      ))
    .parse(input)?;


  let (input, token) = alt((tag("asdf"),)).parse(input)?;
  */
  Ok((input, token))
}

//xxx == for token in tokens
pub fn single_xxxtoken_namexxx(
  input: Input
) -> IResult<Input, Input> {
  let (input, token) = tag("xxxtoken_characterxxx").parse(input)?;
  let (input, _) =
    not(tag("xxxtoken_characterxxx")).parse(input)?;
  Ok((input, token))
}
//xxx == endfor
