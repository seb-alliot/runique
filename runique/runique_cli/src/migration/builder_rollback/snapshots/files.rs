use std::path::{Path, PathBuf};

use super::tracked::{Snapshots, TrackedTable};
use crate::{
    atomic::SourceItems,
    migration::{
        SNAPSHOT_LENGTHS_MARKER, enum_snapshot_file_path, extend_snapshot_file_path,
        generate_enum_snapshot_file, generate_snapshot_file, snapshot_file_path,
        table_snapshot_on_disk, up::apply::prepare::extend_snapshot_content, without_marker,
    },
};

impl TrackedTable {
    /// Where the snapshot of the table is written.
    fn path(&self, migrations_path: &str) -> PathBuf {
        let table = &self.schema.table_name;
        match self.extension {
            true => extend_snapshot_file_path(migrations_path, table).into(),
            false => snapshot_file_path(migrations_path, table).into(),
        }
    }

    /// Where it is now.
    fn path_on_disk(&self, migrations_path: &str) -> PathBuf {
        match self.extension {
            true => self.path(migrations_path),
            false => table_snapshot_on_disk(migrations_path, &self.schema.table_name).into(),
        }
    }

    fn content(&self) -> String {
        let schema = self.written();
        let content = match self.extension {
            true => extend_snapshot_content(&schema),
            false => generate_snapshot_file(&schema),
        };
        match self.lengths {
            true => content,
            // Not known before, not known now.
            false => without_marker(&content, SNAPSHOT_LENGTHS_MARKER),
        }
    }
}

impl Snapshots {
    /// The files that turn the snapshots `before` into these: those that
    /// changed written again, those of what is gone taken away.
    pub(crate) fn files_since(
        &self,
        before: &Snapshots,
        migrations_path: &str,
    ) -> Vec<(PathBuf, SourceItems)> {
        let mut files: Vec<(PathBuf, SourceItems)> = Vec::new();
        let mut kept: Vec<PathBuf> = Vec::new();
        for table in &self.tables {
            let path = table.path(migrations_path);
            let same = before.tables.iter().any(|known| {
                known.path(migrations_path) == path && known.written() == table.written()
            });
            if same {
                kept.push(table.path_on_disk(migrations_path));
            } else {
                let content = SourceItems::Bytes(table.content().into_bytes());
                files.push((path.clone(), content));
            }
            kept.push(path);
        }
        for known in &self.enums {
            let path = PathBuf::from(enum_snapshot_file_path(migrations_path, &known.parsed.name));
            let same = before.enums.iter().any(|held| {
                held.parsed.name == known.parsed.name && held.parsed.values == known.parsed.values
            });
            if !same {
                let content = generate_enum_snapshot_file(&known.parsed);
                files.push((path.clone(), SourceItems::Bytes(content.into_bytes())));
            }
            kept.push(path);
        }
        let on_disk = before
            .tables
            .iter()
            .map(|table| table.path_on_disk(migrations_path))
            .chain(before.enums.iter().map(|known| {
                PathBuf::from(enum_snapshot_file_path(migrations_path, &known.parsed.name))
            }));
        for path in on_disk {
            if !kept.contains(&path) && Path::new(&path).exists() {
                files.push((path, SourceItems::Remove));
            }
        }
        files
    }
}
