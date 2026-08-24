//MESSAGE1
//MESSAGE2

//xxx  /*
// REMINDER: This bock is required to allow template
// auto complete to work. Without it, the
// template isn't valid before the content
// is put in.
pub mod basic;
//xxx */
//

//xxx == for shorthand in basic_shorthands
//xxx pub mod xxxshorthand_keyxxx;
//xxx == endfor

//xxx == for shorthand in basic_shorthands
//xxx use xxxshorthand_keyxxx::*;
//xxx == endfor

use crate::Input;
use crate::parsers::content::Content;
//xxx  /*
// REMINDER: This bock is required to allow template
// auto complete to work. Without it, the
// template isn't valid before the content
// is put in.
use crate::parsers::shorthand_auto::strike::strike_shorthand;
//xxx */
use nom::branch::alt;
use nom::{IResult, Parser};

pub fn shorthand(mut input: Input) -> IResult<Input, Content> {
  input.extra.push("shorthand");
  let (input, payload) = alt((
    //xxx == for shorthand in basic_shorthands
    //xxx xxxshorthand_keyxxx_shorthand,
    //xxx == endfor

    //xxx  /*
    // REMINDER: This bock is required to allow template
    // auto complete to work. Without it, the
    // template isn't valid before the content
    // is put in.
    strike_shorthand,
    //xxx */
  ))
  .parse(input)?;
  Ok((input, payload))
}
