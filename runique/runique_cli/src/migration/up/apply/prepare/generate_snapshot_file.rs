use super::SNAPSHOT_LENGTHS_MARKER;
use crate::migration::{
    orchestrator::instruction::{Create, Delete, File, Instruction, chain},
    types::ParsedSchema,
};

/// Generates the snapshot file (includes FK stmts so diffs detect FK additions/removals).
pub fn generate_snapshot_file(schema: &ParsedSchema) -> String {
    let table = schema.table_name.as_str();
    // Snapshot keeps FKs as separate stmts (never inline) so the `parse_seaorm_source` round-trip is stable.
    let mut up = vec![Instruction::Create(Create::Table {
        schema: schema.clone(),
        forward: Vec::new(),
        renamed: Vec::new(),
        file: File::Snapshot,
    })];
    for name in &schema.extensions {
        up.push(Instruction::Create(Create::Extension {
            name: name.clone(),
        }));
    }
    let mut down: Vec<Instruction> = Vec::new();
    for key in &schema.foreign_keys {
        let name = key.name_in(table);
        up.push(Instruction::Create(Create::Key {
            table: table.to_string(),
            name: name.clone(),
            key: key.clone(),
            target: key.to_table.clone(),
            file: File::Snapshot,
        }));
        down.push(Instruction::Delete(Delete::Key {
            table: table.to_string(),
            name,
            key: key.clone(),
            target: key.to_table.clone(),
            file: File::Snapshot,
        }));
    }
    for index in &schema.indexes {
        up.push(Instruction::Create(Create::Index {
            table: table.to_string(),
            index: index.clone(),
            file: File::Snapshot,
        }));
        down.push(Instruction::Delete(Delete::Index {
            table: table.to_string(),
            index: index.clone(),
            file: File::Snapshot,
        }));
    }
    down.push(Instruction::Delete(Delete::Table {
        name: table.to_string(),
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
