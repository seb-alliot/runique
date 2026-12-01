//! Reading source code into `ParsedSchema`: the `model!{}` DSL, `extend!{}`
//! blocks, and existing SeaORM migration files. The code is laid out by step
//! in `data_folder::read`; here are the names it had before, which the rest
//! of the crate and the tests of `runique` call it by.
pub mod files;

pub use crate::migration::data_folder::read::{enums, extend, model, seaorm, syn_extract};

pub use enums::*;
pub use extend::*;
pub use files::{scan::*, snapshot::parse_create_file};
pub use model::*;
pub use seaorm::*;
pub use syn_extract::*;
