//! `test` command: checks the project is set up for `runique_test`, then runs
//! its tests through `cargo test`, one at a time and with their output shown.
mod declared_tests;
mod project_tests;
mod test_output;
mod test_utils_feature;
pub use project_tests::{COLOR_ENV, run_tests};
