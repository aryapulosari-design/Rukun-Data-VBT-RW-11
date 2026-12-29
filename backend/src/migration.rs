use sea_orm_migration::prelude::*;
pub struct Migrator;
#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(Access), Box::new(RememberDevice)]
    }
}
struct RememberDevice;
impl MigrationName for RememberDevice {
    fn name(&self) -> &str {
        "m002_remember_device"
    }
}
#[async_trait::async_trait]
impl MigrationTrait for RememberDevice {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("../migration/m002_remember_device.sql"))
            .await?;
        Ok(())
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
