use crate::Input;
use nom::{
  IResult, Parser, bytes::complete::tag, sequence::preceded
};
pub fn escaped_backtick(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("`")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_tilde(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("~")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_exclamation(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("!")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_at_sign(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("@")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_octothorpe(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("#")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_dollar_sign(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("$")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_percent_sign(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("%")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_caret(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("^")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_ampersand(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("&")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_astrisk(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("*")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_open_paren(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("(")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_close_paren(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag(")")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_open_curly_bracket(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("{")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_close_curly_bracket(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("}")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_open_bracket(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("[")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_close_bracket(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("]")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_less_than(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("<")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_greater_than(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag(">")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_colon(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag(":")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_pipe(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("|")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_underscore(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("_")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_hyphen(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("-")).parse(input)?;
  Ok((input, result))
  }

             
pub fn escaped_equal_sign(input: Input) -> IResult<Input, Input> {
let (input, result) = preceded(tag("\\"), tag("=")).parse(input)?;
  Ok((input, result))
  }

             
#[cfg(test)]
mod tests {
use super::*;
use pretty_assertions::assert_eq;

#[test]
fn test_escaped_backtick() {
    let content = "\\`";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_backtick(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_tilde() {
    let content = "\\~";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_tilde(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_exclamation() {
    let content = "\\!";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_exclamation(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_at_sign() {
    let content = "\\@";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_at_sign(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_octothorpe() {
    let content = "\\#";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_octothorpe(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_dollar_sign() {
    let content = "\\$";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_dollar_sign(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_percent_sign() {
    let content = "\\%";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_percent_sign(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_caret() {
    let content = "\\^";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_caret(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_ampersand() {
    let content = "\\&";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_ampersand(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_astrisk() {
    let content = "\\*";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_astrisk(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_open_paren() {
    let content = "\\(";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_open_paren(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_close_paren() {
    let content = "\\)";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_close_paren(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_open_curly_bracket() {
    let content = "\\{";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_open_curly_bracket(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_close_curly_bracket() {
    let content = "\\}";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_close_curly_bracket(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_open_bracket() {
    let content = "\\[";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_open_bracket(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_close_bracket() {
    let content = "\\]";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_close_bracket(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_less_than() {
    let content = "\\<";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_less_than(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_greater_than() {
    let content = "\\>";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_greater_than(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_colon() {
    let content = "\\:";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_colon(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_pipe() {
    let content = "\\|";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_pipe(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_underscore() {
    let content = "\\_";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_underscore(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_hyphen() {
    let content = "\\-";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_hyphen(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_equal_sign() {
    let content = "\\=";
    let input = Input::new_extra(content, vec![""]);
      let result = escaped_equal_sign(input).unwrap();
      let left = content;
      let right = result.1.fragment();
      assert_eq!(&left, right);
    }
                 

#[test]
fn test_escaped_backtick_error() {
    let content = "``";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_backtick(input).is_err());
    }
                 

#[test]
fn test_escaped_tilde_error() {
    let content = "~~";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_tilde(input).is_err());
    }
                 

#[test]
fn test_escaped_exclamation_error() {
    let content = "!!";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_exclamation(input).is_err());
    }
                 

#[test]
fn test_escaped_at_sign_error() {
    let content = "@@";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_at_sign(input).is_err());
    }
                 

#[test]
fn test_escaped_octothorpe_error() {
    let content = "##";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_octothorpe(input).is_err());
    }
                 

#[test]
fn test_escaped_dollar_sign_error() {
    let content = "$$";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_dollar_sign(input).is_err());
    }
                 

#[test]
fn test_escaped_percent_sign_error() {
    let content = "%%";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_percent_sign(input).is_err());
    }
                 

#[test]
fn test_escaped_caret_error() {
    let content = "^^";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_caret(input).is_err());
    }
                 

#[test]
fn test_escaped_ampersand_error() {
    let content = "&&";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_ampersand(input).is_err());
    }
                 

#[test]
fn test_escaped_astrisk_error() {
    let content = "**";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_astrisk(input).is_err());
    }
                 

#[test]
fn test_escaped_open_paren_error() {
    let content = "((";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_open_paren(input).is_err());
    }
                 

#[test]
fn test_escaped_close_paren_error() {
    let content = "))";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_close_paren(input).is_err());
    }
                 

#[test]
fn test_escaped_open_curly_bracket_error() {
    let content = "{{";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_open_curly_bracket(input).is_err());
    }
                 

#[test]
fn test_escaped_close_curly_bracket_error() {
    let content = "}}";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_close_curly_bracket(input).is_err());
    }
                 

#[test]
fn test_escaped_open_bracket_error() {
    let content = "[[";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_open_bracket(input).is_err());
    }
                 

#[test]
fn test_escaped_close_bracket_error() {
    let content = "]]";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_close_bracket(input).is_err());
    }
                 

#[test]
fn test_escaped_less_than_error() {
    let content = "<<";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_less_than(input).is_err());
    }
                 

#[test]
fn test_escaped_greater_than_error() {
    let content = ">>";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_greater_than(input).is_err());
    }
                 

#[test]
fn test_escaped_colon_error() {
    let content = "::";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_colon(input).is_err());
    }
                 

#[test]
fn test_escaped_pipe_error() {
    let content = "||";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_pipe(input).is_err());
    }
                 

#[test]
fn test_escaped_underscore_error() {
    let content = "__";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_underscore(input).is_err());
    }
                 

#[test]
fn test_escaped_hyphen_error() {
    let content = "--";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_hyphen(input).is_err());
    }
                 

#[test]
fn test_escaped_equal_sign_error() {
    let content = "==";
    let input = Input::new_extra(content, vec![""]);
    assert!(escaped_equal_sign(input).is_err());
    }
                 
}