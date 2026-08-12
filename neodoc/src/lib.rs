pub mod block;
pub mod bound;
// Deprecate: content in favor of text
pub mod content;
// Deprecate: content_parts in favor of text
pub mod content_parts;
pub mod metadata;
pub mod neo_config;
pub mod payload;
pub mod report;
pub mod section;
pub mod shorthand;
pub mod text;

use nom_locate::LocatedSpan;

// TODO: Deprecate this in favor of the NeoConfig.
#[allow(dead_code)]
const SINGLE_CHARACTERS: [u8; 23] = *b"`~!@#$%^&*(){}[]<>:|_-=";

pub type Input<'a> = LocatedSpan<&'a str, Vec<&'a str>>;
