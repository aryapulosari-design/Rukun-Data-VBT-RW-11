use super::{mail::Invite, security::*};
use crate::{errors::*, models::*, sql, validators::*};
use chrono::NaiveDate;
use sea_orm::{ConnectionTrait, DatabaseConnection};
use serde_json::{Value, json};
use uuid::Uuid;

pub async fn limit(db: &DatabaseConnection, path: &str, v: &Value) -> Result<()> {
    let key = match path {
        "sessions/mfa" => &v["challenge_id"],
        "invitations/accept" | "invitations/preview" | "password/reset" => &v["token"],
        _ => &v["email"],
    }
    .as_str()
    .unwrap_or("");
    let bucket = hash(format!("{path}:{}", key.trim().to_lowercase()));
    let r=row(db,sql!("INSERT INTO rate_limits VALUES($1,1,now()+interval '5 min') ON CONFLICT(bucket) DO UPDATE SET hits=CASE WHEN rate_limits.until_at<=now() THEN 1 ELSE rate_limits.hits+1 END, until_at=CASE WHEN rate_limits.until_at<=now() THEN excluded.until_at ELSE rate_limits.until_at END RETURNING hits",bucket)).await?;
    if get::<i32>(&r, "hits")? > 8 {
        return Err(Error(
            429,
            "RATE_LIMIT",
            "Terlalu banyak percobaan. Coba lagi setelah 5 menit.",
        ));
    }
    Ok(())
}
pub async fn invite_link(tx: &Tx, path: &str, v: &Value) -> Result<Value> {
    let token = hash(text(v, "token").map_err(|_| LINK)?);
    let r=tx.query_one_raw(sql!("SELECT i.*, coalesce(w.name||' · RW '||w.number,'Platform Velkira')||coalesce(' · RT '||t.number,'') region
 FROM invitations i LEFT JOIN rws w ON w.id=i.rw_id LEFT JOIN rts t ON t.id=i.rt_id
 WHERE token_hash=$1 AND used_at IS NULL AND revoked_at IS NULL AND expires_at>now() AND (i.end_on IS NULL OR i.end_on>$2) FOR UPDATE OF i",token,today())).await?.ok_or(LINK)?;
    let kind: String = get(&r, "kind")?;
    if (path == "password/reset") != (kind == "reset") {
        return Err(LINK);
    }
    let invitation: Uuid = get(&r, "id")?;
    let email = open(get(&r, "email_cipher")?)?;
    let current = tx
        .query_one_raw(sql!(
            "SELECT * FROM users WHERE email_normalized=$1 FOR UPDATE",
            &email
        ))
        .await?;
    let existing = current.is_some() && kind == "invite";
    let role: Option<String> = get(&r, "role")?;
    let rw: Option<Uuid> = get(&r, "rw_id")?;
    let rt: Option<Uuid> = get(&r, "rt_id")?;
    let start: NaiveDate = get(&r, "start_on")?;
    let end: Option<NaiveDate> = get(&r, "end_on")?;
    if path == "invitations/preview" {
        let mut data = json!({"kind":kind,"start_on":start,"role":role,"region":get::<String>(&r,"region")?,"end_on":end,"existing":existing});
        if !existing {
            let seed = open(get(&r, "seed")?)?;
            data["qr"] = json!(
                generator(&seed, &email)?
                    .get_qr_base64()
                    .map_err(|_| INTERNAL)?
            );
            data["secret"] = json!(seed);
        }
        return Ok(data);
    }
    let pass = password(v)?;
    let mut output = json!({"request_id":Uuid::new_v4(),"status":"activated"});
    let user: Uuid;
    if kind == "reset" {
        user = get(&r, "user_id")?;
        let encoded = encode(pass).await?;
        tx.execute_raw(sql!(
            "UPDATE users SET password_hash=$1 WHERE id=$2",
            encoded,
            user
        ))
        .await?;
        invalidate(tx, user).await?;
        output["status"] = json!("reset");
    } else {
        let code = text(v, "mfa_enrollment")?;
        if existing {
            let account = current.ok_or(AUTH)?;
            user = get(&account, "id")?;
            verify(pass, get(&account, "password_hash")?).await?;
            check_factor(tx, &account, code).await?;
        } else {
            let seed: Vec<u8> = get(&r, "seed")?;
            otp(seed.clone(), code)?;
            let encoded = encode(pass).await?;
            let backup = Uuid::new_v4().simple().to_string();
            let recovery = hash(&backup);
            if kind == "recover" {
                user = get(&r, "user_id")?;
                tx.execute_raw(sql!("UPDATE users SET password_hash=$1,mfa_ref=$2,recovery_hash=$3,last_step=NULL WHERE id=$4",encoded,seed,recovery,user)).await?;
                invalidate(tx, user).await?;
            } else {
                user = Uuid::new_v4();
                tx.execute_raw(sql!("INSERT INTO users(id,name,email_normalized,password_hash,mfa_ref,recovery_hash) VALUES($1,$2,$3,$4,$5,$6)",user,get::<String>(&r,"name")?,email,encoded,seed,recovery)).await?;
            }
            output["recovery_code"] = json!(backup);
        }
        if kind != "recover" {
            if let Some(rt) = rt {
                row(tx,sql!("SELECT pg_advisory_xact_lock(hashtextextended(id::text,0)) FROM rts WHERE id=$1 AND rw_id=$2",rt,rw)).await?;
            }
            if tx.query_one_raw(sql!("SELECT id FROM assignments WHERE rw_id IS NOT DISTINCT FROM $1 AND rt_id IS NOT DISTINCT FROM $2 AND role=$3 AND (user_id=$4 OR role='ketua_rt') AND revoked_at IS NULL AND daterange(start_on,end_on,'[)') && daterange($5,$6,'[)')",rw,rt,role.clone(),user,start,end)).await?.is_some(){return Err(Error(409,"OCCUPIED","Jabatan sudah aktif. Hubungi pengurus untuk pengalihan."))}
            tx.execute_raw(sql!("INSERT INTO assignments(user_id,role,rw_id,rt_id,start_on,end_on) VALUES($1,$2,$3,$4,$5,$6)",user,role,rw,rt,start,end)).await?;
        }
    }
    tx.execute_raw(sql!(
        "UPDATE invitations SET used_at=now(),seed=NULL WHERE id=$1",
        invitation
    ))
    .await?;
    tx.execute_raw(sql!("INSERT INTO audit_events(actor_id,rw_id,action,object_id,request_id,outcome) VALUES($1,$2,$3,$4,$5,'success')",user,rw,kind,invitation,Uuid::new_v4())).await?;
    Ok(output)
}
async fn invalidate(tx: &Tx, user: Uuid) -> Result<()> {
    tx.execute_raw(sql!(
        "UPDATE sessions SET revoked_at=now() WHERE user_id=$1 AND revoked_at IS NULL",
        user
    ))
    .await?;
    tx.execute_raw(sql!("UPDATE invitations SET revoked_at=now() WHERE user_id=$1 AND kind IN ('reset','recover') AND used_at IS NULL",user)).await?;
    Ok(())
}
pub async fn request(tx: &Tx, v: &Value, recover: bool) -> Result<Value> {
    let mail = email(v)?;
    let receipt = json!({"status":"requested","request_id":Uuid::new_v4()});
    let Some(r) = tx
        .query_one_raw(sql!(
            "SELECT * FROM users WHERE email_normalized=$1 AND disabled_at IS NULL FOR UPDATE",
            &mail
        ))
        .await?
    else {
        if recover {
            encode(random()).await?;
            return Err(AUTH);
        }
        return Ok(receipt);
    };
    let user: Uuid = get(&r, "id")?;
    let kind = if recover {
        verify(password(v)?, get(&r, "password_hash")?).await?;
        if get::<Option<Vec<u8>>>(&r, "recovery_hash")? != Some(hash(text(v, "recovery_code")?)) {
            return Err(AUTH);
        }
        // Consume the backup code only once enrollment succeeds, so a lost email can be reissued.
        invalidate(tx, user).await?;
        "recover"
    } else {
        "reset"
    };
    tx.execute_raw(sql!("UPDATE invitations SET revoked_at=now() WHERE user_id=$1 AND kind=$2 AND revoked_at IS NULL AND used_at IS NULL",user,kind)).await?;
    Invite {
        email: &mail,
        name: &get::<String>(&r, "name")?,
        role: None,
        rw: None,
        rt: None,
        start: today(),
        end: None,
        kind,
        user: Some(user),
    }
    .issue(tx)
    .await?;
    Ok(receipt)
}
async fn check_factor(tx: &Tx, r: &Row, code: &str) -> Result<()> {
    let step = otp(get::<Option<Vec<u8>>>(r, "mfa_ref")?.ok_or(AUTH)?, code)?;
    let user: Uuid = get(r, "id")?;
    if tx.execute_raw(sql!("UPDATE users SET last_step=$1 WHERE id=$2 AND (last_step IS NULL OR last_step<$1) AND disabled_at IS NULL",step,user)).await?.rows_affected()!=1{return Err(Error(401,"OTP_USED","Kode sudah dipakai. Tunggu kode berikutnya."))}
    Ok(())
}
pub async fn login(tx: &Tx, v: &Value, challenge: Option<&str>) -> Result<(Value, String)> {
    let token = random();
    if let Some(cookie) = challenge {
        let cid = id(v, "challenge_id")?;
        let user=tx.query_one_raw(sql!("SELECT u.* FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.id=$1 AND s.token_hash=$2 AND NOT s.verified AND s.revoked_at IS NULL AND s.expires_at>now() AND u.disabled_at IS NULL FOR UPDATE OF s,u",cid,hash(cookie))).await?.ok_or(Error(401,"CHALLENGE_EXPIRED","Verifikasi kedaluwarsa. Silakan masuk ulang."))?;
        check_factor(tx, &user, text(v, "otp")?).await?;
        let uid: Uuid = get(&user, "id")?;
        let ids=tx.query_all_raw(sql!("SELECT id FROM assignments WHERE user_id=$1 AND start_on<=$2 AND (end_on IS NULL OR end_on>$2) AND suspended_at IS NULL AND revoked_at IS NULL ORDER BY created_at",uid,today())).await?.iter().map(|r|get::<Uuid>(r,"id")).collect::<Result<Vec<_>>>()?;
        if ids.is_empty() {
            return Err(Error(403, "NO_ACCESS", "Belum ada penugasan aktif."));
        }
        let active = if ids.len() == 1 { Some(ids[0]) } else { None };
        tx.execute_raw(sql!(
            "UPDATE sessions SET revoked_at=now() WHERE id=$1",
            cid
        ))
        .await?;
        let remember = match v.get("remember_device") {
            None => false,
            Some(value) => value.as_bool().ok_or(INVALID)?,
        };
        let ttl: i32 = if remember { 30 * 86400 } else { 12 * 3600 };
        tx.execute_raw(sql!("INSERT INTO sessions(user_id,assignment_id,token_hash,expires_at,verified,remembered) VALUES($1,$2,$3,now()+$4::int * interval '1 second',true,$5)",uid,active,hash(&token),ttl,remember)).await?;
        tx.execute_raw(sql!("INSERT INTO audit_events(actor_id,action,object_id,request_id,outcome) VALUES($1,'login',$2,$3,'success')",uid,cid,Uuid::new_v4())).await?;
        Ok((
            json!({"status":"verified","assignment_ids":ids,"remember_seconds":if remember {ttl} else {0}}),
            token,
        ))
    } else {
        let mail = email(v)?;
        let pass = password(v)?;
        let Some(user) = tx
            .query_one_raw(sql!(
                "SELECT * FROM users WHERE email_normalized=$1 FOR UPDATE",
                mail
            ))
            .await?
        else {
            encode(random()).await?;
            return Err(AUTH);
        };
        verify(pass, get(&user, "password_hash")?).await?;
        let uid: Uuid = get(&user, "id")?;
        if get::<Option<chrono::DateTime<chrono::Utc>>>(&user,"disabled_at")?.is_some()||tx.query_one_raw(sql!("SELECT 1 FROM assignments WHERE user_id=$1 AND suspended_at IS NULL AND revoked_at IS NULL",uid)).await?.is_none(){return Err(Error(403,"SUSPENDED","Akses dinonaktifkan."))}
        if tx.query_one_raw(sql!("SELECT id FROM invitations WHERE user_id=$1 AND kind='recover' AND revoked_at IS NULL AND used_at IS NULL AND expires_at>now()",uid)).await?.is_some(){return Err(Error(403,"MFA_RECOVERY","Selesaikan pemulihan melalui email Anda atau minta tautan baru."))}
        let cid = Uuid::new_v4();
        tx.execute_raw(sql!("INSERT INTO sessions(id,user_id,token_hash,expires_at) VALUES($1,$2,$3,now()+interval '5 minutes')",cid,uid,hash(&token))).await?;
        Ok((json!({"status":"mfa_required","challenge_id":cid}), token))
    }
}
