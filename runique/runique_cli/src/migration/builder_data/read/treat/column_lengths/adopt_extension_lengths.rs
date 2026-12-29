use crate::migration::{
    builder_data::read::{collect_data::snapshots::SnapshotRead, treat::adopt_lengths},
    types::ParsedSchema,
};

/// The snapshots of the extended tables, ready to be compared: one that
/// doesn't record lengths takes those of the block of its table. A snapshot
/// whose block is gone is left as it is.
pub(crate) fn adopt_extension_lengths(
    snapshots: Vec<SnapshotRead>,
    extensions: &[ParsedSchema],
) -> Vec<ParsedSchema> {
    snapshots
        .into_iter()
        .map(|read| {
            let mut schema = read.schema;
            if !read.records_lengths
                && let Some(block) = extensions
                    .iter()
                    .find(|block| block.table_name == schema.table_name)
            {
                adopt_lengths(&mut schema, block);
            }
            schema
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::ParsedColumn;

    fn table(name: &str, length: Option<u32>) -> ParsedSchema {
        ParsedSchema {
            table_name: name.into(),
            columns: vec![ParsedColumn {
                name: "title".into(),
                max_length: length,
                ..ParsedColumn::default()
            }],
            ..ParsedSchema::default()
        }
    }

    fn read(schema: ParsedSchema, records_lengths: bool) -> SnapshotRead {
        SnapshotRead {
            schema,
            records_lengths,
        }
    }

    fn length_of(schema: &ParsedSchema) -> Option<u32> {
        schema.columns[0].max_length
    }

    // The snapshot takes the block of its own table, not another's.
    #[test]
    fn a_snapshot_without_lengths_takes_the_lengths_of_its_own_table() {
        let blocks = [table("users", Some(10)), table("groups", Some(20))];
        let adopted = adopt_extension_lengths(
            vec![
                read(table("groups", None), false),
                read(table("users", None), false),
            ],
            &blocks,
        );
        assert_eq!(adopted.len(), 2);
        assert_eq!(adopted[0].table_name, "groups");
        assert_eq!(length_of(&adopted[0]), Some(20));
        assert_eq!(adopted[1].table_name, "users");
        assert_eq!(length_of(&adopted[1]), Some(10));
    }

    #[test]
    fn a_snapshot_whose_block_is_gone_is_left_as_it_is() {
        let adopted = adopt_extension_lengths(
            vec![read(table("users", Some(5)), false)],
            &[table("groups", Some(20))],
        );
        assert_eq!(length_of(&adopted[0]), Some(5));
        assert!(adopt_extension_lengths(Vec::new(), &[]).is_empty());
    }

    #[test]
    fn a_snapshot_that_records_lengths_keeps_its_own() {
        let adopted = adopt_extension_lengths(
            vec![read(table("users", Some(5)), true)],
            &[table("users", Some(10))],
        );
        assert_eq!(length_of(&adopted[0]), Some(5));
    }
}
