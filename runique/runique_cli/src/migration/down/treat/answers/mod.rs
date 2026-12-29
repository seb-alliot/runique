//! `migration down` 2.1: the value each group of rows takes, asked in the
//! order the migrations are rolled back.
#[cfg(all(test, feature = "sqlite"))]
mod tests;
mod typed_answers;

#[cfg(test)]
use crate::{
    migration::{down::collect_data::Action, types::ParsedColumn},
    utils::Refusal,
};
#[cfg(test)]
use anyhow::Result;
pub(in crate::migration::down) use typed_answers::{
    Answer, AskValue, Question, answers, not_unique,
};
