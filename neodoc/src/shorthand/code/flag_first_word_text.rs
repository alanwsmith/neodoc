#![allow(warnings)]
use crate::Input;
use crate::content::Content;
use crate::content_parts::escaped_character::{
  escaped_backtick, escaped_colon,
};
use crate::content_parts::single_character::single_backtick;
use nom::branch::alt;
use nom::bytes::complete::{is_not, tag};
use nom::character::complete::multispace1;
use nom::combinator::{eof, not};
use nom::multi::many1;
use nom::sequence::{pair, terminated};
use nom::{IResult, Parser};

pub fn flag_first_word_text(
  mut input: Input
) -> IResult<Input, Content> {
  input.extra.push("flag_first_word_text");
  let (input, result) = alt((
    is_not(":`|<\\ \n\r\t"),
    single_backtick,
    terminated(tag(":"), not(multispace1)),
  ))
  .parse(input)?;
  let content = Content::Text {
    content: result.to_string(),
    subType: "normal".to_string(),
    template: "default".to_string(),
    r#type: "text".to_string(),
  };
  Ok((input, content))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::content::Content;
  use crate::content::test_escaped_span;
  // use crate::content::test_escaped_span;
  use crate::content::test_text_span;
  use crate::report::report;
  use pretty_assertions::assert_eq;
  use rstest::rstest;

  // TODO: set up ``|<<another|tag>>``
  // Also need to do this for every other shorthand
  // and the code shorthand itself.

  #[rstest]
  #[case(
    "Single word that ends at close tokens",
    "alfa``",
    test_text_span("alfa"),
    "``"
  )]
  #[case(
    "Single word that ends at next pipe",
    "alfa|",
    test_text_span("alfa"),
    "|"
  )]
  // #[case(
  //   "Single word that ends at start of another tag",
  //   "alfa<",
  //   test_text_span("alfa"),
  //   "<"
  // )]
  fn code_shorthand_flag_first_word_text_runner(
    #[case] description: &str,
    #[case] given: &str,
    #[case] expected: Content,
    #[case] remainder: &str,
  ) {
    let input = Input::new_extra(given, vec![]);
    match flag_first_word_text.parse(input) {
      Ok(result) => {
        let left = expected;
        assert_eq!(
          left, result.1,
          "\n\nFAILED: {}\n\n",
          description
        );
        assert_eq!(
          &remainder,
          result.0.fragment(),
          "\n\nFAILED: {}\n\n",
          description
        );
      }
      Err(e) => {
        report(e);
        panic!("Parsing Error: {}", description);
      }
    }
  }

  // #[rstest]
  // #[case(
  //   "Fail if the first word ends in a colon followed by spaces",
  //   "alfa: "
  // )]
  // #[case(
  //   "Fail if the first word ends in a colon followed by newline",
  //   "alfa:\n"
  // )]
  // #[case(
  //   "Fail if the first word ends at the end of the file",
  //   "alfa:"
  // )]
  // fn code_shorthand_flag_first_word_text_error_runner(
  //   #[case] description: &str,
  //   #[case] given: &str,
  // ) {
  //   let input = Input::new_extra(given, vec![]);
  //   let result = flag_first_word_text.parse(input);
  //   assert!(result.is_err(), "\n\nFAILED: {}\n\n", description);
  // }

  //
}
