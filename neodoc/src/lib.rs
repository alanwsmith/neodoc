pub mod bound;
pub mod neo_config;
pub mod parsers;
pub mod render_ast;
pub mod report;
pub mod state;
pub mod templates;
pub mod test_runner_auto;

use nom_locate::LocatedSpan;

pub type Input<'a> = LocatedSpan<&'a str, Vec<&'a str>>;
