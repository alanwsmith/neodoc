use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
  #[error("neojinja error")]
  IOError(String),
}

impl From<std::io::Error> for Error {
  fn from(e: std::io::Error) -> Self {
    Error::IOError(e.to_string())
  }
}
