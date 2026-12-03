use crate::parsers::content::Content;
use crate::Input;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::{IResult, Parser};

pub fn all_escaped_shorthand_tokens_as_content(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("all_escaped_shorthand_tokens_as_content");
  let (input, payload) = alt((
    escaped_astrisk,
    escaped_at_symbol,
    escaped_backtick,
    escaped_caret,
    escaped_exclamation_point,
    escaped_greater_than,
    escaped_less_than,
    escaped_percent_sign,
    escaped_open_curly_bracket,
    escaped_close_curly_bracket,
    escaped_open_paren,
    escaped_close_paren,
    //    escaped_plus_sign,
    escaped_semicolon,
    escaped_tilde,
    escaped_underscore,
  ))
  .parse(input)?;
  Ok((input, payload))
}

pub fn escaped_astrisk(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("*").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_at_symbol(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("@").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_caret(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("^").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_exclamation_point(
  input: Input
) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("!").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_semicolon(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag(";").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_less_than(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("<").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_greater_than(
  input: Input
) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag(">").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_backtick(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("`").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_tilde(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("~").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_close_curly_bracket(
  input: Input
) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("}").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_open_curly_bracket(
  input: Input
) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("{").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_open_paren(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("(").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

pub fn escaped_close_paren(
  input: Input
) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag(")").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}

// pub fn escaped_plus_sign(input: Input) -> IResult<Input, Content> {
//   let (input, _) = tag("\\").parse(input)?;
//   let (input, token) = tag("+").parse(input)?;
//   Ok((
//     input,
//     Content::Text {
//       r#type: "text".to_string(),
//       container: "content".to_string(),
//       payload: token.to_string(),
//       template: "default".to_string(),
//       subtype: "escaped".to_string(),
//     },
//   ))
// }

pub fn escaped_underscore(input: Input) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("_").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}
pub fn escaped_percent_sign(
  input: Input
) -> IResult<Input, Content> {
  let (input, _) = tag("\\").parse(input)?;
  let (input, token) = tag("%").parse(input)?;
  Ok((
    input,
    Content::Text {
      r#type: "text".to_string(),
      container: "content".to_string(),
      payload: token.to_string(),
      template: "default".to_string(),
      subtype: "escaped".to_string(),
    },
  ))
}
