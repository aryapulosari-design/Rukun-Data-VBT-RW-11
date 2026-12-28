use crate::{errors::*, models::*, sql, validators::today};
use sea_orm::ConnectionTrait;
use uuid::Uuid;
pub struct Actor {
    pub user: Uuid,
    pub assignment: Uuid,
    pub role: String,
    pub rw: Option<Uuid>,
    pub rt: Option<Uuid>,
}
impl Actor {
    pub fn manages(&self) -> bool {
        matches!(self.role.as_str(), "super_admin" | "admin_rw")
    }
    pub fn platform(&self) -> bool {
        self.role == "super_admin"
    }
    pub async fn load(tx: &Tx, user: Uuid, assignment: Uuid) -> Result<Self> {
        let a=tx.query_one_raw(sql!("SELECT role,rw_id,rt_id FROM assignments WHERE id=$1 AND user_id=$2 AND start_on<=$3 AND (end_on IS NULL OR end_on>$3) AND suspended_at IS NULL AND revoked_at IS NULL FOR UPDATE",assignment,user,today())).await?.ok_or(EXPIRED)?;
        let actor = Self {
            user,
            assignment,
            role: get(&a, "role")?,
            rw: get(&a, "rw_id")?,
            rt: get(&a, "rt_id")?,
        };
        let tenant = if actor.platform() {
            "platform".to_owned()
        } else {
            actor.rw.ok_or(DENIED)?.to_string()
        };
        scope(tx, &tenant, actor.rt).await?;
        Ok(actor)
    }
}
