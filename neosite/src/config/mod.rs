use crate::error::Error;
use serde::Deserialize;
use serde_json;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
  #[serde(rename = "ports")]
  _ports: ConfigPorts,
  #[serde(rename = "contentFileExtensions")]
  _content_file_extensions: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ConfigPorts {
  site: u16,
  admin: u16,
}

impl Config {
  pub fn new() -> Result<Config, Error> {
    let content = fs::read_to_string("neosite.json")?;
    let config: Config = serde_json::from_str(&content)?;
    Ok(config)
  }

  pub fn content_file_extensions(&self) -> &Vec<String> {
    &self._content_file_extensions
  }

  pub fn site_port(&self) -> u16 {
    self._ports.site
  }

  pub fn admin_port(&self) -> u16 {
    self._ports.admin
  }

  // TODO: Move everything to using the config
  // instead of the const
  // TODO: Verify trailing slashes are removed
  // if one is defined.
  // pub fn content_dir(&self) -> PathBuf {
  //   PathBuf::from(crate::constants::CONTENT_DIR)
  // }

  // TODO: Move everything to using the config
  // instead of the const
  // pub fn output_dir(&self) -> PathBuf {
  //   PathBuf::from(crate::constants::OUTPUT_DIR)
  // }

  // pub fn reports_dir(&self) -> PathBuf {
  //   PathBuf::from("_reports")
  // }
}
