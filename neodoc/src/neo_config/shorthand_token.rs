use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ShorthandToken {
  pub name: String,
  pub character: String,
}
