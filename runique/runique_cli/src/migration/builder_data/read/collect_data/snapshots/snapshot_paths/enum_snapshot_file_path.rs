use crate::migration::data::enum_type::file_name;

/// Path to the snapshot of an enum, by the name the database gives it.
pub fn enum_snapshot_file_path(migrations_path: &str, enum_name: &str) -> String {
    format!(
        "{}/snapshots/enums/{}.rs",
        migrations_path,
        file_name(enum_name)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{enum_snapshot_dir, former_snapshot_dir};

    const BASE: &str = "/project/migration/src";

    #[test]
    fn an_enum_snapshot_is_in_its_own_folder_of_the_snapshots() {
        assert_eq!(
            enum_snapshot_dir(BASE),
            "/project/migration/src/snapshots/enums"
        );
        assert_eq!(
            enum_snapshot_file_path(BASE, "genre"),
            "/project/migration/src/snapshots/enums/genre.rs"
        );
        assert_eq!(
            enum_snapshot_file_path(BASE, "\"Genre\""),
            enum_snapshot_file_path(BASE, "genre")
        );
        assert!(enum_snapshot_file_path(BASE, "genre").starts_with(&enum_snapshot_dir(BASE)));
        assert!(enum_snapshot_dir(BASE).starts_with(&former_snapshot_dir(BASE)));
    }
}
