use crate::migration::orchestrator::treat::build::*;

/// A migration file around two bodies that may hold nothing to run: a body
/// without a statement names its `manager` `_manager`, which it doesn't use.
pub(in crate::migration::orchestrator::treat::build) fn wrap_in_file(
    up: &str,
    down: &str,
) -> String {
    let param = |body: &str| {
        if body_has_code(body) {
            "manager"
        } else {
            "_manager"
        }
    };
    format!(
        "use sea_orm_migration::prelude::*;\n\n#[derive(DeriveMigrationName)]\npub struct Migration;\n\n#[async_trait::async_trait]\nimpl MigrationTrait for Migration {{\n    async fn up(&self, {up_param}: &SchemaManager) -> Result<(), DbErr> {{\n{up}\n        Ok(())\n    }}\n\n    async fn down(&self, {down_param}: &SchemaManager) -> Result<(), DbErr> {{\n{down}\n        Ok(())\n    }}\n}}\n",
        up_param = param(up),
        down_param = param(down),
        up = up.trim_end(),
        down = down.trim_end()
    )
}
