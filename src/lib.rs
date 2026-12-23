#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
pub mod color;
pub mod flags;
mod streams;
pub mod terminal;
mod usage;
pub use color::*;
pub use flags::*;
pub use streams::*;
pub use terminal::*;
pub use usage::*;
mod build_info;
mod profile;
pub use build_info::*;
pub use profile::Profile;
