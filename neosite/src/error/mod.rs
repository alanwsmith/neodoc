use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
  #[error("neojinja error")]
  IOError(String),
  #[error("neojinja error")]
  JSONError(String),
}

impl From<serde_json::Error> for Error {
  fn from(e: serde_json::Error) -> Self {
    Error::JSONError(e.to_string())
  }
}

impl From<std::io::Error> for Error {
  fn from(e: std::io::Error) -> Self {
    Error::IOError(e.to_string())
  }
}
