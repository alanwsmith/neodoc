///////////////////////////////////////////////
//MESSAGE1
//MESSAGE2
///////////////////////////////////////////////

use crate::Input;
use crate::parsers::content::Content;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::{IResult, Parser};

pub fn all_escaped_shorthand_tokens_as_content(
  input: Input
) -> IResult<Input, Content> {
  let (input, payload) = alt((
    //xxx == for token in tokens
    //xxx escaped_[@ token.name @],
    //xxx == endfor
    //xxx [# /*
    tag("this-allows-the-template-to-have-auto-complete").map(
      |_| Content::Text {
        category: "text".to_string(),
        container: "content".to_string(),
        payload: "this-allows-the-template-to-have-auto-complete"
          .to_string(),
        template: "default".to_string(),
        subCategory: "escaped".to_string(),
      },
    ),
    //xxx */ #]
  ))
  .parse(input)?;
  Ok((input, payload))
}

//xxx == for token in tokens
pub fn escaped_xxxtoken_namexxx(
  input: Input
) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("xxxtoken_characterxxx").parse(input)?;
  Ok((
    input,
    Content::Text {
      category: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subCategory: "escaped".to_string(),
    },
  ))
}

//xxx == endfor
