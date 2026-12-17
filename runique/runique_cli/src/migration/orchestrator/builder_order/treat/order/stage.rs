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
    /// Values added to an enum: before the tables, which may use them as a
    /// default or in their rows.
    AddEnumValues,
    /// Tables created or changed, models then `extend!{}` blocks.
    Tables,
    /// Values renamed in an enum or taken out of it: once every table has
    /// its new names.
    EnumValues,
    /// Tables dropped: what destroys closes the run, once the keys of the
    /// tables that stay were removed by their own migrations.
    DropTables,
}

impl Order {
    /// Where the files of `stage` run among the others.
    pub(crate) fn of(stage: Stage) -> Order {
        match stage {
            Stage::CreateEnums => Order::CreateEnumTypes,
            Stage::RenameEnums => Order::RenameEnumTypes,
            Stage::AddEnumValues => Order::CreateEnumValues,
            Stage::Tables => Order::CreateTable,
            Stage::EnumValues => Order::RenameEnumValues,
            Stage::DropTables => Order::DeleteTable,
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
    }
}
