#![allow(warnings)]
use crate::Input;
use crate::content::Content;
use crate::content_parts::escaped_character::{escaped_backtick, escaped_colon};
use crate::content_parts::single_character::single_backtick;
use crate::shorthand::code::flag_first_word_escaped::flag_first_word_escaped;
use crate::shorthand::code::flag_first_word_text::flag_first_word_text;
use nom::branch::alt;
use nom::bytes::complete::{is_not, tag};
use nom::character::complete::multispace1;
use nom::combinator::{eof, not};
use nom::multi::many1;
use nom::sequence::{pair, terminated};
use nom::{IResult, Parser};

pub fn flag_first_word(
  mut input: Input
) -> IResult<Input, Vec<Content>> {
  input.extra.push("flag");
  let (input, content) = many1(
        alt((
      flag_first_word_text, flag_first_word_escaped 
    )))
      .parse(input)?;
  let (input, _) = not(pair(tag(":"), multispace1)).parse(input)?;
  let (input, _) = not(eof).parse(input)?;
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
    vec![test_text_span("alfa")], 
    "``"
  )]
  #[case(
    "Single word that ends at next pipe", 
    "alfa|", 
    vec![test_text_span("alfa")], 
    "|"
  )]
  #[case(
    "Single word that ends at start of another tag", 
    "alfa<", 
    vec![test_text_span("alfa")], 
    "<"
  )]
  #[case(
    "Single backtick in the content", 
    "alfa`bravo``", 
    vec![
      test_text_span("alfa"),
      test_text_span("`"),
      test_text_span("bravo"),
    ], 
    "``"
  )]
  #[case(
    "Single colon in content", 
    "alfa:bravo``", 
    vec![
      test_text_span("alfa"),
      test_text_span(":"),
      test_text_span("bravo"),
    ], 
    "``"
  )]
  // #[case(
  //   "Esacped colon at end of word", 
  //   "alfa\\:``", 
  //   vec![
  //     test_text_span("alfa"),
  //     test_escaped_span(":"),
  //   ], 
  //   "``"
  // )]


  fn code_shorthand_flag_first_word_runner(
    #[case] description: &str,
    #[case] given: &str,
    #[case] expected: Vec<Content>,
    #[case] remainder: &str,
  ) {
    let input = Input::new_extra(given, vec![]);
    match flag_first_word.parse(input) {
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

  #[rstest]
  #[case(
    "Fail if the first word ends in a colon followed by spaces",
    "alfa: "
  )]
  #[case(
    "Fail if the first word ends in a colon followed by newline",
    "alfa:\n"
  )]
  #[case(
    "Fail if the first word ends at the end of the file",
    "alfa:"
  )]
  fn code_shorthand_flag_error_runner(
    #[case] description: &str,
    #[case] given: &str,
  ) {
    let input = Input::new_extra(given, vec![]);
    let result = flag_first_word.parse(input);
    assert!(result.is_err(), "\n\nFAILED: {}\n\n", description);
  }

  //
}
