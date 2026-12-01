//! The enum as an object of its own: read from the models, where it is
//! declared once and used by columns, and read back from its snapshot.
mod of_schemas;
mod previous;
mod snapshot;

use crate::migration::{
    helpers::schemas::db_columns,
    paths::enum_snapshot_file_path,
    steps::{generate::generate_enum_snapshot_file, parser::syn_extract::extract_alias_new_str},
    types::{EnumPlace, ParsedEnum, ParsedSchema},
};
use anyhow::Result;
use runique_i18n::tf;
use syn::visit::Visit;

pub use crate::migration::data_folder::read::collect_data::read_enum_snapshots;
pub use of_schemas::enums_of_schemas;
pub use previous::{enum_snapshot_upgrades, previous_enums, with_enum_values};
pub use snapshot::parse_enum_snapshot;
