pub mod block;
pub mod bound;
pub mod characters;
pub mod content;
pub mod content_parts;
pub mod metadata;
pub mod neo_config;
pub mod parsers;
pub mod payload;
pub mod render_ast;
pub mod report;
pub mod section;
pub mod state;
pub mod templates;
pub mod test_runner_auto;

use nom_locate::LocatedSpan;

// TODO: Deprecate this in favor of the NeoConfig.
#[allow(dead_code)]
const SINGLE_CHARACTERS: [u8; 23] = *b"`~!@#$%^&*(){}[]<>:|_-=";

pub type Input<'a> = LocatedSpan<&'a str, Vec<&'a str>>;
