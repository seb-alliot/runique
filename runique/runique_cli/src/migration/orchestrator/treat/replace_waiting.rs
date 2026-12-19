//! Orchestrator 2.2: the files of the run and the migrations never applied.
use super::*;

/// What the run does with the migrations never applied.
#[derive(Debug, Default, PartialEq)]
pub(crate) enum Waiting {
    /// There was none.
    #[default]
    None,
    /// They already say what the run found: that many stay as they are.
    Unchanged(usize),
    /// The run takes the place of these modules.
    Replaced(Vec<String>),
}

impl Migration {
    /// Puts the files of the run in the place of `waiting`, the migrations
    /// never applied (module, content). The snapshots don't hold what these
    /// do, so the run found it again, whole. When both say the same thing,
    /// the run writes no migration and they keep their names.
    pub(in crate::migration::orchestrator) fn replace_waiting(
        mut self,
        waiting: &[(String, String)],
    ) -> Self {
        if waiting.is_empty() {
            return self;
        }
        if says_the_same(&self.files, waiting) {
            self.files = Plan::default();
            self.waiting = Waiting::Unchanged(waiting.len());
        } else {
            let modules = waiting.iter().map(|(module, _)| module.clone());
            self.waiting = Waiting::Replaced(modules.collect());
        }
        self
    }
}

/// Whether `plan` holds the files of `waiting` in the same order, the second
/// they are named with left out.
fn says_the_same(plan: &Plan, waiting: &[(String, String)]) -> bool {
    // A file names the one of its run it starts from.
    let under_former_names = |content: &str| {
        plan.lib_modules
            .iter()
            .zip(waiting)
            .fold(content.to_string(), |content, (module, (former, _))| {
                content.replace(module.as_str(), former)
            })
    };
    plan.lib_modules.len() == waiting.len()
        && plan.lib_modules.iter().zip(&plan.files).zip(waiting).all(
            |((module, (_, content)), (former, written))| {
                without_second(module) == without_second(former)
                    && under_former_names(content) == *written
            },
        )
}

/// `create_posts_table` for `m20260101_000000_create_posts_table`.
fn without_second(module: &str) -> Option<&str> {
    module.splitn(3, '_').nth(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(files: &[(&str, &str)]) -> Migration {
        Migration {
            plan: ExecutionPlan::default(),
            files: Plan {
                files: files
                    .iter()
                    .map(|(module, content)| (format!("src/{module}.rs"), content.to_string()))
                    .collect(),
                lib_modules: files.iter().map(|(module, _)| module.to_string()).collect(),
            },
            waiting: Waiting::None,
        }
    }

    fn waiting(files: &[(&str, &str)]) -> Vec<(String, String)> {
        files
            .iter()
            .map(|(module, content)| (module.to_string(), content.to_string()))
            .collect()
    }

    const OLD: [(&str, &str); 2] = [
        ("m20260101_000000_rename_b_table", "from none"),
        (
            "m20260101_000000_alter_b_table",
            "from m20260101_000000_rename_b_table",
        ),
    ];
    const NEW: [(&str, &str); 2] = [
        ("m20260202_000000_rename_b_table", "from none"),
        (
            "m20260202_000000_alter_b_table",
            "from m20260202_000000_rename_b_table",
        ),
    ];

    #[test]
    fn without_a_migration_waiting_the_run_is_left_as_it_is() {
        let migration = run(&NEW).replace_waiting(&[]);
        assert_eq!(migration.waiting, Waiting::None);
        assert_eq!(migration.files.lib_modules.len(), 2);
    }

    // The second changes the names, and the line that tells where a file of
    // the run starts from: the two runs still say the same thing.
    #[test]
    fn a_run_that_says_the_same_writes_nothing() {
        let migration = run(&NEW).replace_waiting(&waiting(&OLD));
        assert_eq!(migration.waiting, Waiting::Unchanged(2));
        assert!(migration.files.files.is_empty());
        assert!(migration.files.lib_modules.is_empty());
    }

    #[test]
    fn a_run_that_says_something_else_replaces_every_waiting_migration() {
        let replaced = Waiting::Replaced(OLD.map(|(module, _)| module.to_string()).to_vec());
        for (what, files) in [
            ("another content", vec![NEW[0], (NEW[1].0, "from none")]),
            (
                "another table",
                vec![NEW[0], ("m20260202_000000_alter_c_table", NEW[1].1)],
            ),
            ("another order", vec![NEW[1], NEW[0]]),
            ("one less", vec![NEW[0]]),
            (
                "one more",
                vec![NEW[0], NEW[1], ("m20260202_000000_create_c_table", "")],
            ),
            ("nothing left to migrate", vec![]),
        ] {
            let migration = run(&files).replace_waiting(&waiting(&OLD));
            assert_eq!(migration.waiting, replaced, "{what}");
            assert_eq!(migration.files.files.len(), files.len(), "{what}");
        }
    }
}
