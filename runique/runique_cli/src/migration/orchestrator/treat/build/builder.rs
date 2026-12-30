//! The builder of a migration: its two bodies, filled one instruction at a
//! time. Given in any order, each instruction is put where it runs, and
//! `down` is `up` read backwards.
//!
//! ```rust,ignore
//! BuilderPlan::new()
//!     .case(Rename::Column { table, from: "genre".into(), to: "style".into() })
//!     .case(Delete::Column { table, column: former }) // put last, whatever the order
//!     .build()
//! ```
//!
//! A migration holds the same calls on every engine: a call that has nothing
//! to do on one of them says so itself when it runs.
use super::{
    instruction::{Instruction, body},
    wrap_in_file,
};
use crate::migration::utils::Direction;

#[derive(Default)]
pub(in crate::migration::orchestrator::treat::build) struct BuilderPlan {
    instructions: Vec<Instruction>,
}

impl BuilderPlan {
    /// A migration that holds every case, whatever the engine: what differs
    /// between engines is told apart when the migration runs.
    pub(in crate::migration::orchestrator::treat::build) fn new() -> Self {
        Self::default()
    }

    pub(in crate::migration::orchestrator::treat::build) fn case(
        &mut self,
        instruction: impl Into<Instruction>,
    ) -> &mut Self {
        self.instructions.push(instruction.into());
        self
    }

    // ── What surrounds the cases ────────────────────────────────────────────

    /// The cases of `up`, each where it runs.
    pub(in crate::migration::orchestrator::treat::build) fn up(&self) -> String {
        body(&self.instructions, Direction::Up)
    }

    /// The way back: `up` read backwards, each case replaced by its inverse.
    pub(in crate::migration::orchestrator::treat::build) fn down(&self) -> String {
        body(&self.instructions, Direction::Down)
    }

    /// The migration file.
    pub(in crate::migration::orchestrator::treat::build) fn build(&self) -> String {
        wrap_in_file(&self.up(), &self.down())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        orchestrator::treat::build::instruction::{Create, Delete, Rename},
        types::ParsedColumn,
    };

    fn column(name: &str) -> ParsedColumn {
        ParsedColumn {
            name: name.into(),
            ..ParsedColumn::default()
        }
    }

    fn dropped(name: &str) -> Delete {
        Delete::Column {
            table: "books".into(),
            column: column(name),
        }
    }

    fn table_renamed() -> Rename {
        Rename::Table {
            from: "shelf".into(),
            to: "books".into(),
        }
    }

    /// Where `needle` is in `text`.
    fn at(text: &str, needle: &str) -> usize {
        text.find(needle)
            .unwrap_or_else(|| panic!("{needle} in:\n{text}"))
    }

    // Called last first: each case is still put where it runs, what destroys
    // data closing the migration.
    #[test]
    fn the_cases_run_in_their_order_whatever_the_order_of_the_calls() {
        let mut plan = BuilderPlan::new();
        plan.case(dropped("former"))
            .case(Create::Column {
                table: "books".into(),
                column: column("fresh"),
            })
            .case(Rename::Column {
                table: "books".into(),
                from: "title".into(),
                to: "name".into(),
            })
            .case(table_renamed());
        let up = plan.up();

        let (table, renamed, added, dropped) = (
            at(&up, "rename_table"),
            at(&up, "rename_column"),
            at(&up, "add_column"),
            at(&up, "drop_column"),
        );
        assert!(
            table < renamed && renamed < added && added < dropped,
            "{up}"
        );
    }

    // `down` is `up` backwards, each case replaced by its inverse: what was
    // dropped comes back first, the table takes its former name last.
    #[test]
    fn down_is_up_read_backwards() {
        let mut plan = BuilderPlan::new();
        plan.case(table_renamed()).case(dropped("former"));
        let down = plan.down();

        let back = at(&down, r#".add_column(ColumnDef::new(Alias::new("former"))"#);
        let renamed = at(&down, "rename_table");
        assert!(back < renamed, "{down}");
        assert!(!down.contains("drop_column"), "{down}");
        // The table goes back from its new name to the former one.
        assert!(at(&down, r#"Alias::new("books")"#) < at(&down, r#"Alias::new("shelf")"#));
    }
}
