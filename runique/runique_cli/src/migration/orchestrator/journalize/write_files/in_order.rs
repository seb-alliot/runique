use super::*;
use std::collections::HashMap;

impl Stages {
    /// The plan of the whole run: the files the build made, in the order
    /// the sort listed them (`files`), each written as waiting and saying
    /// which migration it starts from.
    pub(crate) fn in_order(self, files: &[RunFile]) -> Plan {
        // What the build made, by its module.
        let mut built: HashMap<String, (String, String)> = self
            .files
            .into_values()
            .flat_map(|stage| stage.lib_modules.into_iter().zip(stage.files))
            .collect();
        let mut plan = Plan::default();
        for file in files {
            if let Some((path, content)) = built.remove(&file.module) {
                plan.files.push((path, mark_waiting(content, &file.from)));
                plan.lib_modules.push(file.module.clone());
            }
        }
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(module: &str, from: &str) -> RunFile {
        RunFile {
            stage: Stage::Tables,
            module: module.to_string(),
            from: from.to_string(),
        }
    }

    // The list of the run decides: its order is the one of the plan, a file
    // it doesn't have is not written, and a file nothing was built for
    // leaves no line.
    #[test]
    fn the_plan_holds_the_listed_files_in_the_order_of_the_list() {
        let mut stages = Stages::default();
        let tables = stages.files_of(Stage::Tables);
        for module in ["b", "a", "not_listed"] {
            tables
                .files
                .push((format!("m/{module}.rs"), format!("// {module}\n")));
            tables.lib_modules.push(module.to_string());
        }

        let plan = stages.in_order(&[file("a", "none"), file("not_built", "a"), file("b", "a")]);

        assert_eq!(plan.lib_modules, ["a", "b"]);
        assert_eq!(
            plan.files,
            [
                (
                    "m/a.rs".to_string(),
                    format!("{WAIT_MIGRATION}\n{FROM_MIGRATION}none\n// a\n")
                ),
                (
                    "m/b.rs".to_string(),
                    format!("{WAIT_MIGRATION}\n{FROM_MIGRATION}a\n// b\n")
                ),
            ]
        );
    }
}
