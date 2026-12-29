mod support;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use rukundata::{sql, validators::today};
use sea_orm::{ConnectionTrait, TransactionTrait};
use serde_json::{Value, json};
use support::*;
use tower::ServiceExt;
use uuid::Uuid;
#[tokio::test]
async fn at_07_filter_dashboard_admin() {
    let mut admin = Fixture::new("admin_rw").await;
    let mut staff = Fixture::new("sekretaris").await;
    admin
        .owner
        .execute_raw(sql!(
            "UPDATE assignments SET rw_id=$1 WHERE id=$2",
            staff.rw,
            admin.assignment
        ))
        .await
        .unwrap();
    admin.login().await;
    staff.login().await;
    staff.send("grants",json!({"permission":"registry.write","reason":"Latihan","expires_at":(chrono::Utc::now()+chrono::Duration::hours(1)).to_rfc3339()}),200).await;
    let sibling = admin
        .send(
            "rts",
            json!({"number":"02","rw_id":staff.rw,"start_on":today()}),
            200,
        )
        .await;
    admin.send("invitations",json!({"role":"ketua_rt","name":"Ketua Uji","email":format!("{}@example.test",Uuid::new_v4()),"rw_id":staff.rw,"rt_id":staff.rt,"start_on":today()}),200).await;
    for (rt, count) in [
        (sibling["id"].as_str().unwrap().to_owned(), 0),
        (staff.rt.to_string(), 1),
    ] {
        let result = admin
            .send(&format!("dashboard?rt_id={rt}"), Value::Null, 200)
            .await;
        let d = &result["data"];
        for key in ["people", "invites", "grants"] {
            assert_eq!(d[key].as_array().unwrap().len(), count, "{key}");
        }
        assert_eq!(d["rts"][0]["id"], rt);
        assert_eq!(d["events"], json!([]));
    }
    let full = admin.send("dashboard", Value::Null, 200).await;
    assert_eq!(full["data"]["people"].as_array().unwrap().len(), 2);
    assert!(!full["data"]["events"].as_array().unwrap().is_empty());
}
#[tokio::test]
async fn at_01_scale_and_rls() {
    let f = Fixture::new("admin_rw").await;
    let tx = f.owner.begin().await.unwrap();
    tx.execute_unprepared(include_str!("../../tests/fixtures/rw11_18.sql"))
        .await
        .unwrap();
    let r=tx.query_one_raw(sql!("SELECT count(*) total FROM rts JOIN rws ON rws.id=rts.rw_id WHERE village_code='SCALE-18'")).await.unwrap().unwrap();
    assert_eq!(r.try_get::<i64>("", "total").unwrap(), 18);
    tx.execute_unprepared("SET LOCAL ROLE rd_app")
        .await
        .unwrap();
    assert!(
        tx.query_one_raw(sql!("SELECT id FROM rts"))
            .await
            .unwrap()
            .is_none()
    );
    rukundata::models::scope(&tx, &f.rw.to_string(), None)
        .await
        .unwrap();
    let r = tx.query_all_raw(sql!("SELECT id FROM rts")).await.unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].try_get::<Uuid>("", "id").unwrap(), f.rt);
    tx.rollback().await.unwrap();
}
#[tokio::test]
async fn at_02_tidak_bisa_mengundang_diri_sendiri() {
    let mut f = Fixture::new("admin_rw").await;
    f.login().await;
    f.send("invitations",json!({"email":f.email.to_uppercase(),"name":"Uji Mandiri","rw_id":f.rw,"rt_id":f.rt,"role":"ketua_rt","start_on":today()}),403).await;
    let data = f.send("dashboard", Value::Null, 200).await;
    assert_eq!(data["data"]["invites"], json!([]));
}
#[tokio::test]
async fn at_02_expiry_resend_revoke() {
    let mut f = Fixture::new("admin_rw").await;
    f.login().await;
    let email = format!("{}@example.test", Uuid::new_v4());
    let inv=f.send("invitations",json!({"email":email,"name":"Uji Masa","rw_id":f.rw,"rt_id":f.rt,"role":"sekretaris","start_on":today()}),200).await;
    let id = inv["id"].as_str().unwrap();
    let token = f.token(&email);
    let dbrow=f.owner.query_one_raw(sql!("SELECT abs(extract(epoch from (expires_at-created_at))-86400)<1 correct FROM invitations WHERE id=$1",id.parse::<Uuid>().unwrap())).await.unwrap().unwrap();
    assert!(dbrow.try_get::<bool>("", "correct").unwrap());
    f.send(&format!("invitations/{id}/resend"), json!({}), 200)
        .await;
    f.send("invitations/preview", json!({"token":token}), 410)
        .await;
    f.send(&format!("invitations/{id}/revoke"), json!({}), 409)
        .await;
    let new = f.token(&email);
    f.send("invitations/preview", json!({"token":new}), 200)
        .await;
    f.owner
        .execute_raw(sql!(
            "UPDATE invitations SET expires_at=now() WHERE id=$1",
            id.parse::<Uuid>().unwrap()
        ))
        .await
        .unwrap();
    f.send("invitations/preview", json!({"token":new}), 410)
        .await;
}
#[tokio::test]
async fn at_03_remember_device() {
    let mut f = Fixture::new("ketua_rt").await;
    let c = f.challenge().await;
    f.send("dashboard", Value::Null, 401).await;
    f.send("sessions/mfa",json!({"challenge_id":c["challenge_id"],"otp":f.otp.generate_current().unwrap(),"remember_device":true}),200).await;
    f.owner
        .execute_raw(sql!(
            "UPDATE sessions SET last_seen_at=now()-interval '2 days' WHERE user_id=$1",
            f.user
        ))
        .await
        .unwrap();
    let current = f.send("sessions/current", Value::Null, 200).await;
    assert!(current["remember_seconds"].as_i64().unwrap() > 2591900);
    f.send("dashboard", Value::Null, 200).await;
    f.owner
        .execute_raw(sql!(
            "UPDATE sessions SET expires_at=now() WHERE user_id=$1",
            f.user
        ))
        .await
        .unwrap();
    f.send("dashboard", Value::Null, 401).await;
}
#[tokio::test]
async fn at_03_timeout_and_throttle() {
    let mut f = Fixture::new("ketua_rt").await;
    f.login().await;
    f.owner
        .execute_raw(sql!(
            "UPDATE sessions SET last_seen_at=now()-interval '30 minutes' WHERE user_id=$1",
            f.user
        ))
        .await
        .unwrap();
    f.send("dashboard", Value::Null, 401).await;
    let addr = format!("{}@example.test", Uuid::new_v4());
    for _ in 0..8 {
        f.send("password/request", json!({"email":addr}), 200).await;
    }
    f.send("password/request", json!({"email":addr}), 429).await;
}
#[tokio::test]
async fn at_01_idempotency_csrf_and_scope() {
    let mut f = Fixture::new("admin_rw").await;
    let other = Fixture::new("admin_rw").await;
    f.login().await;
    f.send(
        "rts",
        json!({"rw_id":other.rw,"number":"03","start_on":today()}),
        404,
    )
    .await;
    f.send("invitations",json!({"rw_id":f.rw,"rt_id":other.rt,"role":"ketua_rt","start_on":today(),"email":"wilayah@example.test","name":"Uji"}),404).await;
    f.send("invitations",json!({"rw_id":f.rw,"role":"super_admin","start_on":today(),"email":"admin@example.test","name":"Uji"}),403).await;
    let key = Uuid::new_v4().to_string();
    let mut saved = Value::Null;
    for (csrf, n, status) in [
        ("", "02", 403),
        (f.csrf.as_str(), "02", 200),
        (f.csrf.as_str(), "02", 200),
        (f.csrf.as_str(), "03", 409),
    ] {
        let req = Request::post("/api/v1/rts")
            .header("origin", "http://localhost:5173")
            .header("content-type", "application/json")
            .header("cookie", &f.cookie)
            .header("x-csrf-token", csrf)
            .header("idempotency-key", &key)
            .body(Body::from(
                json!({"rw_id":f.rw,"number":n,"start_on":today()}).to_string(),
            ))
            .unwrap();
        let res = f.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), status);
        assert_eq!(res.headers()["cache-control"], "no-store");
        if status == 200 {
            let out: Value =
                serde_json::from_slice(&to_bytes(res.into_body(), 2048).await.unwrap()).unwrap();
            if !saved.is_null() {
                assert_eq!(saved, out)
            }
            saved = out;
        }
    }
}
#[tokio::test]
async fn at_06_grant_decision_and_suspension() {
    let mut admin = Fixture::new("admin_rw").await;
    let mut staff = Fixture::new("sekretaris").await;
    admin
        .owner
        .execute_raw(sql!(
            "UPDATE assignments SET rw_id=$1 WHERE id=$2",
            staff.rw,
            admin.assignment
        ))
        .await
        .unwrap();
    staff.login().await;
    admin.login().await;
    let grant=staff.send("grants",json!({"permission":"registry.write","reason":"Draf","expires_at":(chrono::Utc::now()+chrono::Duration::days(1)).to_rfc3339()}),200).await;
    let path = format!("grants/{}/decision", grant["id"].as_str().unwrap());
    let body = json!({"decision":"approve","reason":"Sesuai tugas"});
    staff.send(&path, body.clone(), 403).await;
    admin.send(&path, body, 200).await;
    let data = staff.send("dashboard", Value::Null, 200).await;
    assert_eq!(data["data"]["grants"][0]["state"], "approved");
    admin
        .send(
            &format!("assignments/{}/suspend", staff.assignment),
            json!({}),
            200,
        )
        .await;
    staff.send("dashboard", Value::Null, 401).await;
}
#[tokio::test]
async fn at_03_mfa_recovery() {
    let mut f = Fixture::new("ketua_rt").await;
    let code = Uuid::new_v4().simple().to_string();
    f.owner
        .execute_raw(sql!(
            "UPDATE users SET recovery_hash=$1 WHERE id=$2",
            rukundata::services::security::hash(&code),
            f.user
        ))
        .await
        .unwrap();
    f.login().await;
    let body = json!({"email":f.email,"password":f.pass,"recovery_code":code});
    f.send("mfa/recover", body.clone(), 200).await;
    f.send("dashboard", Value::Null, 401).await;
    let token = f.token(&f.email);
    let detail = f
        .send("invitations/preview", json!({"token":token}), 200)
        .await;
    let otp =
        rukundata::services::security::generator(detail["secret"].as_str().unwrap(), &f.email)
            .unwrap();
    f.send(
        "invitations/accept",
        json!({"token":token,"password":f.pass,"mfa_enrollment":otp.generate_current().unwrap()}),
        200,
    )
    .await;
    f.send("mfa/recover", body, 401).await;
}
