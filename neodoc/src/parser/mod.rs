use crate::parsers::container::Container;
use crate::parsers::sections::sections;
use crate::Input;
use nom::{IResult, Parser};

pub fn parse(source: &str) -> IResult<&str, Container> {
  let input = Input::new_extra(source, vec![]);
  let (input, payload) = sections.parse(input).unwrap();
  Ok((input.fragment(), payload))
}
