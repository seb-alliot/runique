use sea_orm_migration::MigrationName;

use super::*;

// The list and the migrations can't drift apart: each name once, no other.
#[test]
fn the_list_holds_the_name_of_each_framework_migration() {
    let mut names = [
        EihwazUsersMigration.name().to_string(),
        AdminTableMigration.name().to_string(),
        EihwazSessionsMigration.name().to_string(),
        EihwazHistoryMigration.name().to_string(),
        EihwazResetTokensMigration.name().to_string(),
        EihwazIndexesMigration.name().to_string(),
    ];
    names.sort();
    assert_eq!(names, FRAMEWORK_MIGRATION_NAMES);
}
