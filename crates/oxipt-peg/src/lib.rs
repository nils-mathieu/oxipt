//! A simple PEG parser implementation.
//!
//! This is the crate that downstream crates should depend on.

#![no_std]

extern crate alloc;

pub use oxipt_peg_macro::*;

pub mod parser;

#[doc(hidden)]
pub mod _private;
