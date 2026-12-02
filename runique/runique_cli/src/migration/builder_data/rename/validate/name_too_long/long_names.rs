use crate::migration::{
    builder_data::rename::Rename,
    data::{index, key},
};

/// One line per key or index renamed whose new name is too long for the
/// database.
pub(crate) fn long_names<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<String> {
    couples
        .filter_map(|couple| match couple {
            Rename::Key(renamed) => key::rename::check(renamed),
            Rename::Index(renamed) => index::create::check(&renamed.to),
            Rename::Table(_) | Rename::Column(_) | Rename::EnumType(_) | Rename::EnumValue(_) => {
                None
            }
        })
        .collect()
}
