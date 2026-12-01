use super::SNAPSHOT_LENGTHS_MARKER;
use crate::migration::{
    data::key::fk_constraint_name,
    orchestrator::instruction::{Create, Delete, File, Instruction, chain},
    types::ParsedSchema,
};

/// Generates the snapshot file (includes FK stmts so diffs detect FK additions/removals).
pub fn generate_snapshot_file(schema: &ParsedSchema) -> String {
    let table = schema.table_name.as_str();
    // Snapshot keeps FKs as separate stmts (never inline) so the `parser/seaorm.rs` round-trip is stable.
    let mut up = vec![Instruction::Create(Create::Table {
        schema,
        forward: &[],
        file: File::Snapshot,
    })];
    let mut down: Vec<Instruction> = Vec::new();
    for key in &schema.foreign_keys {
        let name = fk_constraint_name(table, &key.from_column, &key.to_table);
        up.push(Instruction::Create(Create::Key {
            table,
            name: name.clone(),
            key,
            file: File::Snapshot,
        }));
        down.push(Instruction::Delete(Delete::Key {
            table,
            name,
            key,
            file: File::Snapshot,
        }));
    }
    for index in &schema.indexes {
        up.push(Instruction::Create(Create::Index {
            table,
            named_for: table,
            index,
            file: File::Snapshot,
        }));
        down.push(Instruction::Delete(Delete::Index {
            table,
            named_for: table,
            index,
            file: File::Snapshot,
        }));
    }
    down.push(Instruction::Delete(Delete::Table {
        name: table,
        if_exists: false,
    }));
    let up = format!("{}        Ok(())\n", chain(&up));
    let down = format!("{}        Ok(())\n", chain(&down));

    format!(
        "{SNAPSHOT_LENGTHS_MARKER}\n\
    use sea_orm_migration::prelude::*;\n\n\
    #[derive(DeriveMigrationName)]\n\
    pub struct Migration;\n\n\
    #[async_trait::async_trait]\n\
    impl MigrationTrait for Migration {{\n\
        async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {{\n\
    {up}\
        }}\n\n\
        async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {{\n\
    {down}\
        }}\n\
    }}\n",
        up = up,
        down = down,
    )
}
