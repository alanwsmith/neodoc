//use crate::transform_error::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct Report {
  // pub transformErrors: Vec<TransformError>,
}

impl Report {
  pub fn new() -> Report {
    Report {
  //    transformErrors: vec![],
    }
  }
}

impl Default for Report {
  fn default() -> Self {
    Self::new()
  }
}
