use crate::{
    authorization::Actor,
    errors::*,
    middleware::header,
    models::*,
    services::{akses, auth, security::*},
    sql,
    validators::*,
};
use axum::{
    Json,
    body::Bytes,
    extract::{OriginalUri, Query, State},
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
};
use loco_rs::prelude::{AppContext, ConnectionTrait, Routes, TransactionTrait};
use serde_json::{Value, json};
use std::collections::HashMap;
use uuid::Uuid;

pub async fn ready(State(ctx): State<AppContext>) -> Response {
    match ctx
        .db
        .query_one_raw(sql!("SELECT current_database()='rd_e2e' AS e2e WHERE current_user='rd_app' AND current_setting('server_version_num')::int BETWEEN 160000 AND 169999 AND to_regclass('public.rts') IS NOT NULL AND to_regclass('public.audit_events') IS NOT NULL AND to_regclass('public.request_keys') IS NOT NULL AND EXISTS(SELECT FROM pg_class WHERE oid=to_regclass('public.rts') AND relrowsecurity)"))
        .await
    {
        Ok(Some(row)) if matches!(row.try_get::<bool>("", "e2e"), Ok(true)) && std::env::var("APP_ENV").as_deref() == Ok("e2e") => (StatusCode::OK, [("x-rukundata-e2e", "1")]).into_response(),
        Ok(Some(_)) => StatusCode::OK.into_response(),
        _ => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}
pub fn routes() -> Routes {
    let mut routes = Routes::at("/api/v1");
    for path in [
        "/sessions",
        "/sessions/mfa",
        "/invitations/preview",
        "/invitations/accept",
        "/password/request",
        "/password/reset",
        "/mfa/recover",
    ] {
        routes = routes.post(path, public)
    }
    for path in [
        "/rws",
        "/rts",
        "/invitations",
        "/assignments/{id}/replace",
        "/assignments/{id}/suspend",
        "/assignments/{id}/reactivate",
        "/invitations/{id}/resend",
        "/invitations/{id}/revoke",
        "/grants",
        "/grants/{id}/decision",
        "/sessions/context",
    ] {
        routes = routes.post(path, private)
    }
    routes
        .get("/sessions/current", private)
        .get("/dashboard", private)
        .get("/rts", private)
        .delete("/sessions/current", private)
        .delete("/sessions", private)
}
fn cookie(h: &HeaderMap) -> &str {
    header(h, "cookie")
        .split(';')
        .find_map(|s| s.trim().strip_prefix("rd_session="))
        .unwrap_or("")
}
fn csrf(token: &str) -> String {
    hex::encode(hash(format!("rd-csrf|{token}")))
}
fn response(data: Value, token: Option<&str>, rotate: bool) -> Response {
    let seconds = data["remember_seconds"].as_i64().unwrap_or(0);
    let mut r = Json(data).into_response();
    if let Some(key) = token {
        r.headers_mut()
            .insert("x-csrf-token", csrf(key).parse().unwrap());
        if rotate {
            let expiry = if key.is_empty() {
                "; Max-Age=0".to_owned()
            } else if seconds > 0 {
                format!("; Max-Age={seconds}")
            } else {
                String::new()
            };
            r.headers_mut().insert(
                "set-cookie",
                format!("rd_session={key}; Path=/api; Secure; HttpOnly; SameSite=Strict{expiry}")
                    .parse()
                    .unwrap(),
            );
        }
    }
    r
}
fn parse(bytes: Bytes) -> Result<Value> {
    let v: Value = serde_json::from_slice(&bytes)
        .map_err(|_| Error(400, "BAD_JSON", "Format permintaan tidak valid."))?;
    if !v.is_object() {
        return Err(INVALID);
    }
    Ok(v)
}
async fn public(
    State(ctx): State<AppContext>,
    OriginalUri(uri): OriginalUri,
    h: HeaderMap,
    body: Bytes,
) -> Result<Response> {
    let path = uri.path().trim_start_matches("/api/v1/");
    let v = parse(body)?;
    if path == "sessions"
        && v.as_object()
            .is_some_and(|fields| fields.keys().any(|k| k != "email" && k != "password"))
    {
        return Err(INVALID);
    }
    auth::limit(&ctx.db, path, &v).await?;
    let tx = ctx.db.begin().await?;
    scope(&tx, "auth", None).await?;
    let mut token = None;
    let data = match path {
        "sessions" | "sessions/mfa" => {
            let (out, key) =
                auth::login(&tx, &v, (path == "sessions/mfa").then(|| cookie(&h))).await?;
            token = Some(key);
            out
        }
        "password/request" | "mfa/recover" => auth::request(&tx, &v, path == "mfa/recover").await?,
        "invitations/preview" | "invitations/accept" | "password/reset" => {
            auth::invite_link(&tx, path, &v).await?
        }
        _ => return Err(MISSING),
    };
    tx.commit().await?;
    Ok(response(data, token.as_deref(), true))
}
async fn private(
    State(ctx): State<AppContext>,
    OriginalUri(uri): OriginalUri,
    method: Method,
    h: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
    body: Bytes,
) -> Result<Response> {
    let path = uri.path().trim_start_matches("/api/v1/");
    let key = cookie(&h);
    let write = method != Method::GET;
    if key.is_empty() {
        return Err(EXPIRED);
    }
    if write
        && (header(&h, "x-csrf-token") != csrf(key) || header(&h, "idempotency-key").is_empty())
    {
        return Err(DENIED);
    }
    let tx = ctx.db.begin().await?;
    scope(&tx, "auth", None).await?;
    let session=tx.query_one_raw(sql!("UPDATE sessions s SET last_seen_at=now() FROM users u WHERE s.user_id=u.id AND u.disabled_at IS NULL AND s.token_hash=$1 AND s.verified AND s.revoked_at IS NULL AND s.expires_at>now() AND (s.remembered OR s.last_seen_at>now()-interval '30 min') RETURNING s.id,s.user_id,s.assignment_id,u.name,CASE WHEN s.remembered THEN greatest(1,floor(extract(epoch from s.expires_at-now()))::bigint) ELSE 0 END AS remember_seconds",hash(key))).await?.ok_or(EXPIRED)?;
    let sid: Uuid = get(&session, "id")?;
    let user: Uuid = get(&session, "user_id")?;
    let active: Option<Uuid> = get(&session, "assignment_id")?;
    let mut rotate = None;
    let data = if method == Method::DELETE {
        tx.execute_raw(sql!("UPDATE sessions SET revoked_at=now() WHERE user_id=$1 AND (id=$2 OR $3) AND revoked_at IS NULL",user,sid,path=="sessions")).await?;
        tx.execute_raw(sql!("INSERT INTO audit_events(actor_id,action,object_id,request_id,outcome) VALUES($1,$2,$3,$4,'success')",user,if path=="sessions"{"logout_all"}else{"logout"},sid,Uuid::new_v4())).await?;
        rotate = Some(String::new());
        json!({"status":"logged_out","request_id":Uuid::new_v4()})
    } else if path.starts_with("sessions/") {
        let contexts=list(&tx,sql!("SELECT jsonb_build_object('id',a.id,'role',a.role,'region',coalesce(w.name||' · RW '||w.number,'Platform Velkira')||coalesce(' · RT '||t.number,'')) data FROM assignments a LEFT JOIN rws w ON w.id=a.rw_id LEFT JOIN rts t ON t.id=a.rt_id WHERE a.user_id=$1 AND a.start_on<=$2 AND (a.end_on IS NULL OR a.end_on>$2) AND a.revoked_at IS NULL AND a.suspended_at IS NULL ORDER BY a.created_at",user,today())).await?;
        let mut selected = active;
        if path == "sessions/context" {
            let chosen = id(&parse(body)?, "assignment_id")?;
            if !contexts.iter().any(|x| x["id"] == json!(chosen)) {
                return Err(DENIED);
            }
            let new = random();
            tx.execute_raw(sql!(
                "UPDATE sessions SET assignment_id=$1,token_hash=$2 WHERE id=$3",
                chosen,
                hash(&new),
                sid
            ))
            .await?;
            tx.execute_raw(sql!("INSERT INTO audit_events(actor_id,assignment_id,action,object_id,request_id,outcome) VALUES($1,$2,'switch',$2,$3,'success')",user,chosen,Uuid::new_v4())).await?;
            selected = Some(chosen);
            rotate = Some(new);
        }
        if !contexts.iter().any(|x| x["id"] == json!(selected)) {
            selected = None
        }
        json!({"status":"verified","active":selected,"contexts":contexts,"remember_seconds":get::<i64>(&session,"remember_seconds")?,"name":get::<String>(&session,"name")?})
    } else {
        let a = Actor::load(&tx, user, active.ok_or(DENIED)?).await?;
        if write {
            let v = parse(body)?;
            let version = header(&h, "if-match").trim_matches('"').parse::<i64>().ok();
            let digest = hash(format!("{version:?}:{v}"));
            let key_hash = hash(header(&h, "idempotency-key"));
            let prev=tx.query_one_raw(sql!("SELECT result,payload_hash FROM request_keys WHERE assignment_id=$1 AND operation=$2 AND key_hash=$3 AND expires_at>now()",a.assignment,path,key_hash.clone())).await?;
            if let Some(r) = prev {
                if get::<Vec<u8>>(&r, "payload_hash")? != digest {
                    return Err(CONFLICT);
                }
                get::<Value>(&r, "result")?
            } else {
                let out = match akses::change(&tx, &a, path, &v, version).await {
                    Ok(out) => out,
                    Err(e) if matches!(e.0, 403 | 404 | 409) => {
                        tx.rollback().await?;
                        let audit = ctx.db.begin().await?;
                        scope(&audit, "auth", None).await?;
                        let event = path.split('/').next().unwrap_or("unknown");
                        audit.execute_raw(sql!("INSERT INTO audit_events(actor_id,assignment_id,rw_id,action,request_id,outcome,reason) VALUES($1,$2,$3,$4,$5,'denied',$6)",user,a.assignment,a.rw,event,Uuid::new_v4(),e.1)).await?;
                        audit.commit().await?;
                        return Err(e);
                    }
                    Err(e) => return Err(e),
                };
                tx.execute_raw(sql!("INSERT INTO request_keys(assignment_id,rw_id,operation,key_hash,payload_hash,result,expires_at) VALUES($1,$2,$3,$4,$5,$6,now()+interval '24 hours') ON CONFLICT(assignment_id,operation,key_hash) DO UPDATE SET payload_hash=excluded.payload_hash,result=excluded.result,expires_at=excluded.expires_at",a.assignment,a.rw,path,key_hash,digest,out.clone())).await?;
                let reason = if path == "rts" {
                    Some(format!(
                        "RT {}-{}",
                        text(&out["data"], "number")?,
                        text(&out["data"], "end_number")?
                    ))
                } else {
                    v["reason"].as_str().map(|_| "alasan_tercatat".to_owned())
                };
                tx.execute_raw(sql!("INSERT INTO audit_events(actor_id,assignment_id,rw_id,action,object_id,request_id,outcome,reason) VALUES($1,$2,$3,$4,$5,$6,'success',$7)",user,a.assignment,a.rw.or_else(||id(&v,"rw_id").ok()),path,id(&out,"id")?,Uuid::new_v4(),reason)).await?;
                out
            }
        } else {
            let rt = params
                .get("rt_id")
                .map(|s| s.parse::<Uuid>().map_err(|_| INVALID))
                .transpose()?;
            let cursor = params
                .get("cursor")
                .map(|s| s.parse::<Uuid>().map_err(|_| INVALID))
                .transpose()?;
            akses::dashboard(&tx, &a, path, rt, cursor).await?
        }
    };
    tx.commit().await?;
    Ok(response(
        data,
        Some(rotate.as_deref().unwrap_or(key)),
        rotate.is_some(),
    ))
}
