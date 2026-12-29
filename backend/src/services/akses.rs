use super::{
    mail::{Invite, deliver},
    security::*,
};
use crate::{authorization::Actor, errors::*, models::*, sql, validators::*};
use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::ConnectionTrait;
use serde_json::{Value, json};
use uuid::Uuid;

pub async fn dashboard(
    tx: &Tx,
    a: &Actor,
    path: &str,
    rt: Option<Uuid>,
    cursor: Option<Uuid>,
) -> Result<Value> {
    if let Some(id) = rt {
        // Verify visibility with the original assignment before narrowing this transaction.
        let region = row(tx, sql!("SELECT rw_id FROM rts WHERE id=$1", id)).await?;
        let rw: Uuid = get(&region, "rw_id")?;
        scope(tx, &rw.to_string(), Some(id)).await?;
    }
    let paged = path == "rts";
    let mut rts=list(tx,sql!("SELECT jsonb_build_object('id',id,'version',version,'data',jsonb_build_object('rw_id',rw_id,'number',number,'start_on',start_on)) data
         FROM rts WHERE (rw_id=$1 OR $2) AND (id=$3 OR $3 IS NULL) AND (id=$4 OR $4 IS NULL)
         AND ($5::uuid IS NULL OR id>$5) ORDER BY CASE WHEN NOT $6 THEN number::int END,id
         LIMIT CASE WHEN $6 THEN 101 END",a.rw,a.platform(),a.rt,rt,cursor,paged)).await?;
    if paged {
        if rts.len() > 100 {
            rts.truncate(100);
            return Ok(json!({"items":rts,"next_cursor":rts[99]["id"]}));
        }
        return Ok(json!({"items":rts}));
    }
    let rws=list(tx,sql!("SELECT jsonb_build_object('id',id,'number',number,'name',name) data FROM rws WHERE (id=$1 OR $2) ORDER BY name,number",a.rw,a.platform())).await?;
    let mut data = json!({"role":a.role,"rts":rts,"rws":rws});
    if a.manages() {
        data["people"]=json!(list(tx,sql!("SELECT jsonb_build_object('id',a.id,'user_id',u.id,'own',a.user_id=$2,'version',a.version,'name',u.name,'rw_id',a.rw_id,'rt_id',a.rt_id,'role',a.role,'start_on',a.start_on,'end_on',a.end_on,'suspended',a.suspended_at IS NOT NULL,'active',a.start_on<=$1 AND a.suspended_at IS NULL) data FROM assignments a JOIN users u ON u.id=a.user_id WHERE a.rw_id IS NOT NULL AND (a.end_on IS NULL OR a.end_on>$1) AND a.revoked_at IS NULL ORDER BY a.created_at DESC",today(),a.user)).await?);
        data["invites"]=json!(list(tx,sql!("SELECT jsonb_build_object('id',id,'version',version,'name',name,'rw_id',rw_id,'rt_id',rt_id,'role',role,'expired',expires_at<=now(),'start_on',start_on,'end_on',end_on) data FROM invitations WHERE kind='invite' AND used_at IS NULL AND revoked_at IS NULL ORDER BY created_at DESC")).await?);
        // Events are recorded at RW level and cannot be attributed to a single RT.
        data["events"] = if rt.is_some() {
            json!([])
        } else {
            json!(list(tx,sql!("SELECT jsonb_build_object('action',action,'time',created_at,'outcome',outcome) data FROM audit_events ORDER BY created_at DESC LIMIT 5")).await?)
        };
    }
    data["grants"]=json!(list(tx,sql!("SELECT jsonb_build_object('id',g.id,'version',g.version,'permission',g.permission,'state',g.state,'expires_at',g.expires_at,'name',u.name,'reason',g.reason,'own',a.user_id=$1) data FROM grants g JOIN assignments a ON a.id=g.assignment_id JOIN users u ON u.id=a.user_id WHERE (g.assignment_id=$2 OR $3) AND g.expires_at>now() AND a.revoked_at IS NULL AND (a.end_on IS NULL OR a.end_on>$4) ORDER BY g.created_at DESC",a.user,a.assignment,a.role=="admin_rw",today())).await?);
    Ok(item(a.assignment, 1, data))
}

pub async fn change(
    tx: &Tx,
    a: &Actor,
    path: &str,
    v: &Value,
    version: Option<i64>,
) -> Result<Value> {
    if path == "grants" {
        let permission = text(v, "permission")?;
        if a.role != "sekretaris" || !matches!(permission, "import.prepare" | "registry.write") {
            return Err(DENIED);
        }
        let expires = text(v, "expires_at")?
            .parse::<DateTime<Utc>>()
            .map_err(|_| INVALID)?;
        if expires <= Utc::now() || expires > Utc::now() + chrono::Duration::days(30) {
            return Err(INVALID);
        }
        let new = Uuid::new_v4();
        tx.execute_raw(sql!("INSERT INTO grants(id,rw_id,assignment_id,permission,reason,expires_at) VALUES($1,$2,$3,$4,$5,$6)",new,a.rw,a.assignment,permission,text(v,"reason")?,expires)).await?;
        return Ok(item(new, 1, json!({})));
    }
    if !a.manages() {
        return Err(DENIED);
    }
    let new = Uuid::new_v4();
    match path {
        "rws" if a.platform() => {
            tx.execute_raw(sql!(
                "INSERT INTO rws(id,village_code,number,name) VALUES($1,$2,$3,$4)",
                new,
                text(v, "village_code")?.to_uppercase(),
                number(v)?,
                text(v, "name")?
            ))
            .await?;
        }
        "rts" => {
            let rw = id(v, "rw_id")?;
            row(tx, sql!("SELECT id FROM rws WHERE id=$1", rw)).await?;
            let first = region_number(v, "number")?;
            let last = if v.get("end_number").is_some() {
                region_number(v, "end_number")?
            } else {
                first
            };
            if last < first {
                return Err(Error(
                    422,
                    "INVALID_RANGE",
                    "Nomor akhir harus sama atau lebih besar dari nomor awal.",
                ));
            }
            tx.execute_raw(sql!(
                "INSERT INTO rts(id,rw_id,number,start_on)
                 SELECT CASE WHEN n=$3 THEN $1::uuid ELSE gen_random_uuid() END,
                        $2, CASE WHEN n<10 THEN '0' ELSE '' END || n::text, $5
                 FROM generate_series($3::int,$4::int) AS n",
                new,
                rw,
                first,
                last,
                date(v, "start_on")?
            ))
            .await
            .map_err(|e| match Error::from(e) {
                Error(409, "DUPLICATE", _) => Error(
                    409,
                    "DUPLICATE",
                    "Ada nomor RT yang sudah terdaftar di RW ini. Tidak ada RT yang ditambahkan.",
                ),
                other => other,
            })?;
            return Ok(item(
                new,
                1,
                json!({
                    "number": format!("{first:02}"), "end_number": format!("{last:02}"),
                    "count": last - first + 1
                }),
            ));
        }
        "invitations" => return invite(tx, a, v).await,
        _ => {
            let parts = path.split('/').collect::<Vec<_>>();
            let [kind, object, action] = parts.as_slice() else {
                return Err(DENIED);
            };
            let target = object.parse::<Uuid>().map_err(|_| MISSING)?;
            return manage(tx, a, kind, target, action, v, version).await;
        }
    }
    Ok(item(new, 1, json!({})))
}
async fn invite(tx: &Tx, a: &Actor, v: &Value) -> Result<Value> {
    let rw = id(v, "rw_id")?;
    let role = text(v, "role")?;
    let start = date(v, "start_on")?;
    let end = if v["end_on"].is_null() {
        None
    } else {
        Some(date(v, "end_on")?)
    };
    if end.is_some_and(|d| d <= start || d <= today()) {
        return Err(INVALID);
    }
    row(
        tx,
        sql!(
            "SELECT pg_advisory_xact_lock(hashtextextended(id::text,1)) FROM rws WHERE id=$1",
            rw
        ),
    )
    .await?;
    let rt = match role {
        "admin_rw" if a.platform() && v["rt_id"].is_null() => None,
        "ketua_rt" | "sekretaris" => {
            let rt = id(v, "rt_id")?;
            row(tx,sql!("SELECT id FROM rts WHERE id=$1 AND rw_id=$2 AND start_on<=$3 AND (end_on IS NULL OR end_on>$3)",rt,rw,start)).await?;
            Some(rt)
        }
        _ => return Err(DENIED),
    };
    let address = email(v)?;
    if tx
        .query_one_raw(sql!(
            "SELECT id FROM users WHERE id=$1 AND email_normalized=$2",
            a.user,
            address.clone()
        ))
        .await?
        .is_some()
    {
        return Err(Error(
            403,
            "SELF_ASSIGNMENT",
            "Anda tidak bisa mengundang diri sendiri. Minta pengurus lain yang berwenang untuk mengundang Anda.",
        ));
    }
    if tx.query_one_raw(sql!("SELECT 1 FROM invitations WHERE rw_id=$1 AND rt_id IS NOT DISTINCT FROM $2 AND email_hash=$3 AND role=$4 AND used_at IS NULL AND revoked_at IS NULL AND expires_at>now()",rw,rt,hash(&address),role)).await?.is_some(){return Err(Error(409,"PENDING","Undangan masih aktif. Gunakan Kirim ulang."))}
    if role=="ketua_rt"&&tx.query_one_raw(sql!("SELECT 1 FROM assignments WHERE rt_id=$1 AND role='ketua_rt' AND revoked_at IS NULL AND daterange(start_on,end_on,'[)') && daterange($2,$3,'[)')",rt,start,end)).await?.is_some(){return Err(Error(409,"OCCUPIED","Sudah ada ketua. Gunakan Ganti ketua untuk serah terima."))}
    let inv = Invite {
        email: &address,
        name: text(v, "name")?,
        role: Some(role),
        rw: Some(rw),
        rt,
        start,
        end,
        kind: "invite",
        user: None,
    }
    .issue(tx)
    .await?;
    Ok(item(inv, 1, json!({})))
}
fn check_version(r: &Row, version: Option<i64>) -> Result<i64> {
    let old = get::<i64>(r, "version")?;
    if version != Some(old) {
        return Err(CONFLICT);
    }
    Ok(old + 1)
}
async fn manage(
    tx: &Tx,
    a: &Actor,
    kind: &str,
    target: Uuid,
    action: &str,
    v: &Value,
    version: Option<i64>,
) -> Result<Value> {
    let next;
    match kind {
        "invitations" => {
            let r=row(tx,sql!("SELECT * FROM invitations WHERE id=$1 AND kind='invite' AND used_at IS NULL AND revoked_at IS NULL FOR UPDATE",target)).await?;
            if !a.platform() && get::<String>(&r, "role")? == "admin_rw" {
                return Err(DENIED);
            }
            next = check_version(&r, version)?;
            match action {
                "resend" => {
                    if get::<Option<NaiveDate>>(&r, "end_on")?.is_some_and(|d| d <= today()) {
                        return Err(LINK);
                    }
                    let token = random();
                    let seed = seal(&totp_rs::Secret::generate_secret().to_encoded().to_string())?;
                    tx.execute_raw(sql!("UPDATE invitations SET token_hash=$1,expires_at=now()+interval '24 hours',seed=$2 WHERE id=$3",hash(&token),seed,target)).await?;
                    deliver(&open(get(&r, "email_cipher")?)?, "invite", &token, target).await?;
                }
                "revoke" => {
                    tx.execute_raw(sql!(
                        "UPDATE invitations SET revoked_at=now(),seed=NULL WHERE id=$1",
                        target
                    ))
                    .await?;
                }
                _ => return Err(DENIED),
            }
        }
        "grants" if a.role == "admin_rw" && action == "decision" => {
            let r=row(tx,sql!("SELECT g.*,a.user_id FROM grants g JOIN assignments a ON a.id=g.assignment_id WHERE g.id=$1 AND g.expires_at>now() AND a.revoked_at IS NULL AND a.suspended_at IS NULL AND a.start_on<=$2 AND (a.end_on IS NULL OR a.end_on>$2) FOR UPDATE OF g",target,today())).await?;
            if get::<Uuid>(&r, "user_id")? == a.user {
                return Err(DENIED);
            }
            next = check_version(&r, version)?;
            let state = match (get::<String>(&r, "state")?.as_str(), text(v, "decision")?) {
                ("pending", "approve") => "approved",
                ("pending", "reject") => "rejected",
                ("approved", "revoke") => "revoked",
                _ => return Err(CONFLICT),
            };
            text(v, "reason")?;
            tx.execute_raw(sql!(
                "UPDATE grants SET approved_by_id=$1,state=$2 WHERE id=$3",
                a.assignment,
                state,
                target
            ))
            .await?;
        }
        "assignments" => {
            let r=row(tx,sql!("SELECT * FROM assignments WHERE id=$1 AND revoked_at IS NULL AND (end_on IS NULL OR end_on>$2) FOR UPDATE",target,today())).await?;
            let role: String = get(&r, "role")?;
            let rw: Uuid = get::<Option<Uuid>>(&r, "rw_id")?.ok_or(DENIED)?;
            let old: Uuid = get(&r, "user_id")?;
            if old == a.user || role == "admin_rw" && !a.platform() {
                return Err(DENIED);
            }
            next = check_version(&r, version)?;
            let mut immediate = true;
            match action {
                "suspend" | "reactivate" => {
                    let stop = action == "suspend";
                    if stop && role == "admin_rw" {
                        row(tx,sql!("SELECT pg_advisory_xact_lock(hashtextextended(id::text,1)) FROM rws WHERE id=$1",rw)).await?;
                        if tx.query_one_raw(sql!("SELECT 1 FROM assignments WHERE rw_id=$1 AND id<>$2 AND role='admin_rw' AND suspended_at IS NULL AND revoked_at IS NULL AND start_on<=$3 AND (end_on IS NULL OR end_on>$3)",rw,target,today())).await?.is_none(){return Err(Error(409,"LAST_ADMIN","Aktifkan pengganti sebelum menonaktifkan admin terakhir."))}
                    }
                    tx.execute_raw(sql!("UPDATE assignments SET suspended_at=CASE WHEN $1 THEN now() ELSE NULL END WHERE id=$2",stop,target)).await?;
                }
                "replace" if role == "ketua_rt" => {
                    let replacement = id(v, "new_user_id")?;
                    if replacement == a.user {
                        return Err(Error(
                            403,
                            "SELF_ASSIGNMENT",
                            "Pilih pengurus lain sebagai pengganti.",
                        ));
                    }
                    let when = date(v, "effective_on")?;
                    text(v, "reason")?;
                    if when < today()
                        || when < get::<NaiveDate>(&r, "start_on")?
                        || get::<Option<NaiveDate>>(&r, "end_on")?.is_some_and(|d| when >= d)
                        || old == replacement
                    {
                        return Err(INVALID);
                    }
                    let rt: Uuid = get(&r, "rt_id")?;
                    row(tx,sql!("SELECT pg_advisory_xact_lock(hashtextextended(id::text,0)) FROM rts WHERE id=$1",rt)).await?;
                    if tx.query_one_raw(sql!("SELECT id FROM assignments WHERE rt_id=$1 AND role='ketua_rt' AND id<>$2 AND revoked_at IS NULL AND (end_on IS NULL OR end_on>$3)",rt,target,when)).await?.is_some(){return Err(CONFLICT)}
                    row(tx,sql!("SELECT id FROM assignments WHERE user_id=$1 AND rw_id=$2 AND rt_id=$3 AND role='sekretaris' AND suspended_at IS NULL AND revoked_at IS NULL AND start_on<=$4 AND (end_on IS NULL OR end_on>$4) FOR UPDATE",replacement,rw,rt,when)).await?;
                    immediate = when == today();
                    tx.execute_raw(sql!("UPDATE assignments SET end_on=$1,revoked_at=CASE WHEN $2 THEN now() ELSE NULL END WHERE id=$3",when,immediate,target)).await?;
                    tx.execute_raw(sql!("INSERT INTO assignments(user_id,rw_id,rt_id,role,start_on,end_on) VALUES($1,$2,$3,'ketua_rt',$4,$5)",replacement,rw,rt,when,get::<Option<NaiveDate>>(&r,"end_on")?)).await?;
                }
                _ => return Err(DENIED),
            }
            if immediate {
                tx.execute_raw(sql!("UPDATE sessions SET revoked_at=now() WHERE assignment_id=$1 AND revoked_at IS NULL",target)).await?;
                tx.execute_raw(sql!("UPDATE grants SET state='revoked' WHERE assignment_id=$1 AND state IN ('pending','approved')",target)).await?;
            }
        }
        _ => return Err(DENIED),
    }
    Ok(item(target, next, json!({})))
}
