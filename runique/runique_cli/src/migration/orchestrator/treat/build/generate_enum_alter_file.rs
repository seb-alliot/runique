use super::{builder::BuilderPlan, enum_file::nothing_to_run};
use crate::migration::{
    data::enum_value::{create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue},
    types::EnumStorage,
};

/// Generates the migration file that changes the values of the enum
/// `enum_name`, for a database that keeps its enums as `storage`: the values
/// renamed, added and removed.
///
/// `down` is `up` read backwards, each instruction replaced by its inverse:
/// a renamed value takes its former name back; a value that was added
/// stays, no engine taking a value out of an enum. A value taken out is not
/// migrated: the file says so.
///
/// On a database that has nothing to run for the enum, the file is still
/// written, and says so: applied, it is what records the enum, its name and
/// its values.
pub fn generate_enum_alter_file(
    enum_name: &str,
    renamed: &[RenameEnumValue],
    created: &[CreateEnumValue],
    deleted: &[DeleteEnumValue],
    storage: EnumStorage,
) -> String {
    let mut plan = BuilderPlan::plan(storage);
    for rename in renamed {
        plan.rename_enum_value(&rename.enum_name, &rename.from, &rename.to, &rename.places);
    }
    for value in created {
        plan.create_enum_value(&value.enum_name, &value.value);
    }
    for value in deleted {
        plan.delete_enum_value(&value.enum_name, &value.value);
    }
    plan.when_nothing_runs(nothing_to_run(enum_name)).build()
}
