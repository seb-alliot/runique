use crate::migration::{builder_data::update::Update, data::column};

/// One line per column whose type changed and is not migrated yet.
pub(crate) fn unmigrated_types<'a>(couples: impl Iterator<Item = &'a Update>) -> Vec<String> {
    couples
        .filter_map(|couple| match couple {
            Update::Column(updated) => column::update::check(updated),
            Update::EnumColumn(_) => None,
        })
        .collect()
}
