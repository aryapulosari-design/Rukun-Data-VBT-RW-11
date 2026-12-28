use sea_orm::{ConnectionTrait, Database, DatabaseConnection, TransactionTrait};
use uuid::Uuid;

async fn owner() -> DatabaseConnection {
    dotenvy::from_filename(".env.test").ok();
    let url = std::env::var("MIGRATION_URL").unwrap();
    assert!(url.ends_with("/rd_test"));
    Database::connect(url).await.unwrap()
}

#[tokio::test]
async fn at_01_nomor_rt_unik_per_rw() {
    let db = owner().await;
    let tx = db.begin().await.unwrap();
    let code = Uuid::new_v4();
    let check = format!("
        INSERT INTO rws(village_code, number, name) VALUES ('{code}','11','Kelurahan Uji'), ('{code}','12','Kelurahan Uji');
        INSERT INTO rts(rw_id, number, start_on) SELECT id,'01',current_date FROM rws WHERE village_code='{code}'");
    tx.execute_unprepared(&check)
        .await
        .expect("RT 01 harus dapat dibuat di dua RW yang berbeda");
    let duplicate = tx.execute_unprepared(&format!("INSERT INTO rts(rw_id,number,start_on) SELECT id,'01',current_date FROM rws WHERE village_code='{code}' AND number='11'")).await.unwrap_err();
    assert!(matches!(
        duplicate.sql_err(),
        Some(sea_orm::SqlErr::UniqueConstraintViolation(_))
    ));
    tx.rollback().await.unwrap();
}
