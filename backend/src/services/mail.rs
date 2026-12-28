use super::security::*;
use crate::{errors::*, models::*, sql, validators::today};
use chrono::NaiveDate;
use sea_orm::{ConnectionTrait, DatabaseConnection, TransactionTrait};
use totp_rs::Secret;
use uuid::Uuid;
pub struct Invite<'a> {
    pub email: &'a str,
    pub name: &'a str,
    pub role: Option<&'a str>,
    pub rw: Option<Uuid>,
    pub rt: Option<Uuid>,
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub kind: &'a str,
    pub user: Option<Uuid>,
}
impl Invite<'_> {
    pub async fn issue(self, tx: &Tx) -> Result<Uuid> {
        let token = random();
        let secret = if self.kind == "reset" {
            None
        } else {
            Some(seal(&Secret::generate_secret().to_encoded().to_string())?)
        };
        let lifetime = if matches!(self.kind, "reset" | "recover") {
            15
        } else {
            1440
        };
        let id = Uuid::new_v4();
        tx.execute_raw(sql!("INSERT INTO invitations(id,kind,rw_id,rt_id,role,name,email_cipher,email_hash,token_hash,seed,user_id,start_on,end_on,expires_at)
 VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,now()+make_interval(mins=>$14))",id,self.kind,self.rw,self.rt,self.role,self.name,seal(self.email)?,hash(self.email),hash(&token),secret,self.user,self.start,self.end,lifetime)).await?;
        deliver(self.email, self.kind, &token, id).await?;
        Ok(id)
    }
}
pub async fn deliver(email: &str, kind: &str, token: &str, id: Uuid) -> Result<()> {
    if !matches!(
        std::env::var("APP_ENV").as_deref(),
        Ok("local" | "test" | "e2e")
    ) {
        return Err(INTERNAL);
    }
    let dir = std::path::PathBuf::from(std::env::var("MAIL_DIR").map_err(|_| INTERNAL)?);
    let path = if kind == "reset" {
        "atur-ulang"
    } else {
        "aktivasi"
    };
    let origin = std::env::var("APP_ORIGIN").map_err(|_| INTERNAL)?;
    let mail = serde_json::json!({"to":email,"kind":kind,"url":format!("{origin}/{path}#{token}")});
    let file = dir.join(format!("{id}-{}.json", Uuid::new_v4()));
    tokio::fs::write(file, mail.to_string())
        .await
        .map_err(|_| INTERNAL)
}
pub async fn bootstrap(db: &DatabaseConnection, email: &str) -> Result<()> {
    let tx = db.begin().await?;
    scope(&tx, "auth", None).await?;
    tx.execute_unprepared("SELECT pg_advisory_xact_lock(11001)")
        .await?;
    if tx
        .query_one_raw(sql!("SELECT 1 FROM assignments WHERE role='super_admin'"))
        .await?
        .is_some()
    {
        return Err(Error(
            409,
            "ADMIN_EXISTS",
            "Super Admin sudah ada. Gunakan halaman masuk atau pilih Lupa kata sandi.",
        ));
    }
    if tx.query_one_raw(sql!(
        "SELECT 1 FROM invitations WHERE kind='bootstrap' AND used_at IS NULL AND expires_at>now() AND revoked_at IS NULL"
    )).await?.is_some() {
        return Err(Error(409, "BOOTSTRAP_PENDING", "Undangan Super Admin masih aktif. Buka undangan pertama di kotak surat lokal. Undangan berlaku 24 jam sejak dibuat."));
    }
    Invite {
        email,
        name: "Admin Platform",
        role: Some("super_admin"),
        rw: None,
        rt: None,
        start: today(),
        end: None,
        kind: "bootstrap",
        user: None,
    }
    .issue(&tx)
    .await?;
    tx.commit().await?;
    Ok(())
}
