use crate::errors::*;
use sea_orm::{ConnectionTrait, DatabaseTransaction, QueryResult, Statement, TryGetable};
use serde_json::{Value, json};
use uuid::Uuid;
pub type Tx = DatabaseTransaction;
pub type Row = QueryResult;
#[macro_export]
macro_rules! sql {($s:expr $(,$v:expr)* $(,)?)=>{sea_orm::Statement::from_sql_and_values(sea_orm::DbBackend::Postgres,$s,vec![$(sea_orm::Value::from($v)),*])}}
pub async fn row(db: &impl ConnectionTrait, q: Statement) -> Result<Row> {
    db.query_one_raw(q).await?.ok_or(MISSING)
}
pub fn get<T: TryGetable>(r: &Row, k: &str) -> Result<T> {
    Ok(r.try_get("", k)?)
}
pub fn item(id: Uuid, version: i64, data: Value) -> Value {
    json!({"id":id,"version":version,"data":data})
}
pub async fn scope(tx: &Tx, rw: &str, rt: Option<Uuid>) -> Result<()> {
    row(
        tx,
        crate::sql!(
            "SELECT set_config('rd.scope',$1,true), set_config('rd.rt',$2,true)",
            rw,
            rt.map(|id| id.to_string()).unwrap_or_default()
        ),
    )
    .await?;
    Ok(())
}
pub async fn list(tx: &Tx, query: Statement) -> Result<Vec<Value>> {
    tx.query_all_raw(query)
        .await?
        .iter()
        .map(|r| get(r, "data"))
        .collect()
}
