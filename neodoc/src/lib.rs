pub mod bound;
// pub mod neo_config;
pub mod neo_error;
pub mod parsers;
pub mod render;
pub mod report;
pub mod state;
pub mod templates;
pub mod test_runner_auto;

pub type Input<'a> = LocatedSpan<&'a str, Vec<&'a str>>;

use nom_locate::LocatedSpan;
