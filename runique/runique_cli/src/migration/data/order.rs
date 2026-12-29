/// When an action runs in `up`, from first to last. What is in the way goes
/// before the columns change, what depends on them comes after, and what
/// destroys data closes the migration. `down` runs the other way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Order {
    CreateExtensions,
    CreateEnumTypes,
    RenameEnumTypes,
    CreateEnumValues,
    RenameTable,
    CreateTable,
    RenameIndexes,
    RenameKeys,
    DeleteKeys,
    DeleteIndexes,
    RenameColumns,
    ModifyColumns,
    CreateColumns,
    CreateIndexes,
    CreateKeys,
    CreateCycleKeys,
    RenameEnumValues,
    DeleteEnumValues,
    DeleteColumns,
    DeleteTable,
    DeleteEnumTypes,
}
