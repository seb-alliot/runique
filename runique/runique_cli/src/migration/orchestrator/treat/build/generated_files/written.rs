use crate::migration::{orchestrator::treat::build::*, utils::module_file_path};

/// The files of the run as they are written, in the order of `files`: each
/// under `migrations_path`, tagged as waiting and saying which migration it
/// starts from, its module registered in `lib.rs` in the same order.
pub(crate) fn written(files: &[RunFile], migrations_path: &str, storage: EnumStorage) -> Plan {
    let mut plan = Plan::default();
    for file in files {
        plan.files.push((
            module_file_path(migrations_path, &file.module),
            mark_waiting(file.changes.content(storage), &file.from),
        ));
        plan.lib_modules.push(file.module.clone());
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(module: &str, from: &str) -> RunFile {
        RunFile {
            module: module.to_string(),
            from: from.to_string(),
            changes: FileChanges::CreateEnum(CreateEnumType {
                name: module.to_string(),
                values: vec!["A".into()],
            }),
        }
    }

    // The plan decides: its order is the one written, each file under its
    // module, tagged as waiting with what it starts from, then its content.
    #[test]
    fn each_file_is_written_in_the_order_of_the_plan() {
        let files = [file("b", "none"), file("a", "b")];

        let plan = written(&files, "m", EnumStorage::Database);

        assert_eq!(plan.lib_modules, ["b", "a"]);
        let expected: Vec<(String, String)> = files
            .iter()
            .map(|file| {
                (
                    format!("m/{}.rs", file.module),
                    format!(
                        "{WAIT_MIGRATION}\n{FROM_MIGRATION}{}\n{}",
                        file.from,
                        file.changes.content(EnumStorage::Database)
                    ),
                )
            })
            .collect();
        assert_eq!(plan.files, expected);
        assert!(written(&[], "m", EnumStorage::Database).files.is_empty());
    }
}
