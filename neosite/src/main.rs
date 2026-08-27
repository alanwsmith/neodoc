pub mod error;

use crate::error::Error;
use neodoc::parser::parse;

fn main() -> Result<(), Error> {
  let input = std::fs::read_to_string("content/index.neo")?;
  let result = parse(&input);

  dbg!(&result);

  println!("Hello, world!");
  Ok(())
}
