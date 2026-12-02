/// When an action runs in `up`, from first to last. What is in the way goes
/// before the columns change, what depends on them comes after, and what
/// destroys data closes the migration. `down` runs the other way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Order {
    CreateEnumTypes,
    RenameEnumTypes,
    CreateTable,
    RenameTable,
    RenameIndexes,
    RenameKeys,
    RenameColumns,
    DeleteIndexes,
    DeleteKeys,
    ModifyColumns,
    CreateColumns,
    CreateKeys,
    CreateIndexes,
    CreateCycleKeys,
    RenameEnumValues,
    CreateEnumValues,
    DeleteEnumValues,
    DeleteColumns,
    DeleteTable,
    DeleteEnumTypes,
}
