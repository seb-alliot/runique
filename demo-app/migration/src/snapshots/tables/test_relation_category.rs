// runique: column lengths recorded
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("test_relation_category"))
                    .if_not_exists()
                    .col(ColumnDef::new(Alias::new("id")).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Alias::new("name")).string().not_null())
                    .col(ColumnDef::new(Alias::new("parent_id")).integer().null())
                    .to_owned()
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("test_relation_category_parent_id_test_relation_category_fkey")
                    .from(Alias::new("test_relation_category"), Alias::new("parent_id"))
                    .to(Alias::new("test_relation_category"), Alias::new("id"))
                    .on_delete(ForeignKeyAction::Cascade)
                    .on_update(ForeignKeyAction::NoAction)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_test_relation_category_parent_id")
                    .table(Alias::new("test_relation_category"))
                    .col(Alias::new("parent_id"))
                    .to_owned(),
            )
            .await?;

        Ok(())
}

async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_foreign_key(
                ForeignKey::drop()
                    .table(Alias::new("test_relation_category"))
                    .name("test_relation_category_parent_id_test_relation_category_fkey")
                    .to_owned(),
            )
            .await?;

        manager
            .drop_index(Index::drop().name("idx_test_relation_category_parent_id").table(Alias::new("test_relation_category")).to_owned())
            .await?;

        manager
            .drop_table(Table::drop()
                .table(Alias::new("test_relation_category"))
                .to_owned())
            .await?;
        Ok(())
}
}
