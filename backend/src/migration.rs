use sea_orm_migration::prelude::*;
pub struct Migrator;
#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(Access)]
    }
}
struct Access;
impl MigrationName for Access {
    fn name(&self) -> &str {
        "m001_access"
    }
}
#[async_trait::async_trait]
impl MigrationTrait for Access {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("../migration/m001_access.sql"))
            .await?;
        Ok(())
    }
}
