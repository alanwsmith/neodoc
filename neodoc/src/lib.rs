#![allow(unused)]
pub mod block;
pub mod bound;
pub mod content;
pub mod content_parts;
pub mod metadata;
pub mod neo_config;
pub mod payload;
pub mod report;
pub mod section;
pub mod shorthand;

use nom_locate::LocatedSpan;
use serde::Deserialize;
use std::collections::BTreeMap;

#[allow(dead_code)]
const SINGLE_CHARACTERS: [u8; 23] = *b"`~!@#$%^&*(){}[]<>:|_-=";

pub type Input<'a> = LocatedSpan<&'a str, Vec<&'a str>>;
