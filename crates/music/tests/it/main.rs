//! The music crate's integration tests, one binary: reading, writing and emitting songs.
//! One binary links once and starts once; a test that needs a process of its
//! own is a file beside this directory instead, saying why.

mod asm;
mod blob;
mod canonical;
mod common;
mod fuzz;
#[cfg(feature = "piano")]
mod piano;
mod samples;
mod short_blocks;
mod subpattern;
mod text;
mod upgrade;
