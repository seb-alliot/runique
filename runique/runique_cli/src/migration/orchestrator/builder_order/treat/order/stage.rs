use super::*;

/// What the files of a run are for. A stage has no place of its own:
/// `Order::of` gives it one, the same order the instructions of a file run in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Enums that don't exist yet: before the tables, which name them.
    CreateEnums,
    /// Enums that take another name: before the tables, which name them as
    /// the models do.
    RenameEnums,
    /// Values added to an enum, and those renamed in an enum that is an
    /// object of the database: before the tables, which may use them as a
    /// default or in their rows.
    AddEnumValues,
    /// Tables that take another name, with their indexes and their keys:
    /// before the others, which name them as the models do.
    RenameTables,
    /// Tables created or changed, models then `extend!{}` blocks.
    Tables,
    /// Values taken out of an enum, or renamed in the rows of an enum kept as
    /// text: once every table has its new names.
    EnumValues,
    /// Tables dropped: what destroys closes the run, once the keys of the
    /// tables that stay were removed by their own migrations.
    DropTables,
    /// Enums no model declares any more: once no column uses them, and
    /// first on the way down.
    DropEnums,
}

impl Order {
    /// Where the files of `stage` run among the others.
    pub(crate) fn of(stage: Stage) -> Order {
        match stage {
            Stage::CreateEnums => Order::CreateEnumTypes,
            Stage::RenameEnums => Order::RenameEnumTypes,
            Stage::AddEnumValues => Order::CreateEnumValues,
            Stage::RenameTables => Order::RenameTable,
            Stage::Tables => Order::CreateTable,
            Stage::EnumValues => Order::RenameEnumValues,
            Stage::DropTables => Order::DeleteTable,
            Stage::DropEnums => Order::DeleteEnumTypes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stage_runs_at_the_place_of_what_it_holds() {
        assert!(Order::of(Stage::CreateEnums) == Order::CreateEnumTypes);
        assert!(Order::of(Stage::RenameEnums) == Order::RenameEnumTypes);
        assert!(Order::of(Stage::AddEnumValues) == Order::CreateEnumValues);
        assert!(Order::of(Stage::Tables) == Order::CreateTable);
        assert!(Order::of(Stage::EnumValues) == Order::RenameEnumValues);
        assert!(Order::of(Stage::DropTables) == Order::DeleteTable);
        assert!(Order::of(Stage::DropEnums) == Order::DeleteEnumTypes);
    }
}
