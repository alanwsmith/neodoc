//MESSAGE1
//MESSAGE2

//xxx == for shorthand in shorthands
//xxx pub mod xxxshorthand_keyxxx;
//xxx == endfor
//

//xxx == for shorthand in shorthands
//xxx use xxxshorthand_keyxxx::*;
//xxx == endfor

use crate::Input;
use crate::parsers::content::Content;
use crate::parsers::shorthand_auto::underline::underline_shorthand;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::{IResult, Parser};

pub fn shorthand(mut input: Input) -> IResult<Input, Content> {
  let (input, payload) = alt((
    //xxx == for shorthand in shorthands
    //xxx xxxshorthand_keyxxx_shorthand,
    //xxx == endfor

    //xxx  /*
    underline_shorthand,
    //xxx */
  ))
  .parse(input)?;
  Ok((input, payload))
}
