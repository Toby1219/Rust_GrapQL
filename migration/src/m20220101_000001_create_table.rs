use sea_orm_migration::{prelude::*, sea_orm::{Schema, DatabaseBackend}};
use entities::{author, books, member, loan};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let schema = Schema::new(DatabaseBackend::Postgres);

        manager.create_table(schema.create_table_from_entity(author::Entity)).await?;
        manager.create_table(schema.create_table_from_entity(books::Entity)).await?;
        manager.create_table(schema.create_table_from_entity(member::Entity)).await?;
        manager.create_table(schema.create_table_from_entity(loan::Entity)).await?;

        Ok(())

    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(author::Entity).to_owned()).await?;
        manager.drop_table(Table::drop().table(books::Entity).to_owned()).await?;
        manager.drop_table(Table::drop().table(member::Entity).to_owned()).await?;
        manager.drop_table(Table::drop().table(loan::Entity).to_owned()).await?;

        Ok(())
 
    }
}
