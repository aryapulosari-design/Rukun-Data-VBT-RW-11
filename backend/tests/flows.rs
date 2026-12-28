mod support;
use serde_json::{Value, json};
use support::*;
use uuid::Uuid;
#[tokio::test]
async fn at_01_rt_berurutan_dan_atomik() {
    let mut f = Fixture::new("admin_rw").await;
    f.login().await;
    let rw = f.rw;
    let range = |first: &str, last: &str| json!({"rw_id":rw,"number":first,"end_number":last,"start_on":rukundata::validators::today()});
    f.send("rts", range("02", "18"), 200).await;
    let data = f.send("rts", Value::Null, 200).await;
    let mut numbers: Vec<_> = data["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rt| rt["data"]["number"].as_str().unwrap())
        .collect();
    numbers.sort();
    assert_eq!(
        numbers,
        (1..=18).map(|n| format!("{n:02}")).collect::<Vec<_>>()
    );
    f.send("rts", range("22", "19"), 422).await;
    f.send("rts", range("19", "1000"), 422).await;
    f.send("rts", range("19", ""), 422).await;
    f.send(
        "rts",
        json!({"rw_id":rw,"number":"020","start_on":rukundata::validators::today()}),
        200,
    )
    .await;
    f.send("rts", range("19", "21"), 409).await;
    let data = f.send("rts", Value::Null, 200).await;
    assert_eq!(data["items"].as_array().unwrap().len(), 19);
}
#[tokio::test]
async fn at_02_invite() {
    let mut f = Fixture::new("admin_rw").await;
    f.login().await;
    let email = format!("{}@example.test", Uuid::new_v4());
    f.send("invitations",json!({"name":"Ketua Uji","email":email,"rw_id":f.rw,"rt_id":f.rt,"role":"ketua_rt","start_on":(chrono::Utc::now()+chrono::Duration::hours(7)).date_naive()}),200).await;
    let token = f.token(&email);
    let detail = f
        .send("invitations/preview", json!({"token":token}), 200)
        .await;
    let otp = totp_rs::TOTP::new(
        totp_rs::Algorithm::SHA1,
        6,
        0,
        30,
        totp_rs::Secret::Encoded(detail["secret"].as_str().unwrap().to_owned())
            .to_bytes()
            .unwrap(),
        None,
        email,
    )
    .unwrap();
    let body = json!({"token":token,"password":Uuid::new_v4(),"mfa_enrollment":otp.generate_current().unwrap()});
    f.send("invitations/accept", body.clone(), 200).await;
    f.send("invitations/accept", body, 410).await;
}
#[tokio::test]
async fn at_03_challenge_only() {
    let mut f = Fixture::new("ketua_rt").await;
    let c = f.challenge().await;
    assert_eq!(c["status"], "mfa_required");
    f.send("dashboard", Value::Null, 401).await;
    f.send(
        "sessions/mfa",
        json!({"challenge_id":c["challenge_id"],"otp":f.otp.generate_current().unwrap()}),
        200,
    )
    .await;
    let d = f.send("dashboard", Value::Null, 200).await;
    assert_eq!(d["data"]["role"], "ketua_rt");
}
#[tokio::test]
async fn at_04_reset() {
    let mut f = Fixture::new("ketua_rt").await;
    f.login().await;
    f.send("password/request", json!({"email":f.email}), 200)
        .await;
    let old = f.token(&f.email);
    tokio::time::sleep(std::time::Duration::from_millis(30)).await;
    f.send("password/request", json!({"email":f.email}), 200)
        .await;
    let body = json!({"token":f.token(&f.email),"password":Uuid::new_v4()});
    f.send(
        "password/reset",
        json!({"token":old,"password":Uuid::new_v4()}),
        410,
    )
    .await;
    f.send("password/reset", body.clone(), 200).await;
    f.send("password/reset", body, 410).await;
    f.send("dashboard", Value::Null, 401).await;
}
#[tokio::test]
async fn at_05_replace() {
    use sea_orm::ConnectionTrait;
    let mut old = Fixture::new("ketua_rt").await;
    old.login().await;
    let mut admin = Fixture::new("admin_rw").await;
    let next = Fixture::new("sekretaris").await;
    admin.owner.execute_unprepared(&format!("UPDATE assignments SET rw_id='{}' WHERE id='{}'; UPDATE assignments SET rw_id='{}',rt_id='{}' WHERE id='{}'",old.rw,admin.assignment,old.rw,old.rt,next.assignment)).await.unwrap();
    admin.login().await;
    admin.owner.execute_raw(rukundata::sql!(
        "INSERT INTO assignments(user_id,rw_id,rt_id,role,start_on) VALUES($1,$2,$3,'sekretaris',$4)",
        admin.user,old.rw,old.rt,rukundata::validators::today()
    )).await.unwrap();
    admin.send(&format!("assignments/{}/replace",old.assignment),json!({"new_user_id":admin.user,"effective_on":rukundata::validators::today(),"reason":"uji_mandiri"}),403).await;
    old.send("dashboard", Value::Null, 200).await;
    admin.send(&format!("assignments/{}/replace",old.assignment),json!({"new_user_id":next.user,"effective_on":(chrono::Utc::now()+chrono::Duration::hours(7)).date_naive(),"reason":"akhir_masa"}),200).await;
    old.send("dashboard", Value::Null, 401).await;
    assert!(
        old.owner
            .query_one_raw(rukundata::sql!(
                "SELECT 1 FROM assignments WHERE id=$1 AND end_on IS NOT NULL",
                old.assignment
            ))
            .await
            .unwrap()
            .is_some()
    );
}
#[tokio::test]
async fn at_06_secretary() {
    let mut f = Fixture::new("sekretaris").await;
    f.login().await;
    f.send("grants",json!({"permission":"import.prepare","reason":"Pendataan","expires_at":(chrono::Utc::now()+chrono::Duration::hours(2)).to_rfc3339()}),200).await;
    f.send("grants",json!({"permission":"import.commit","reason":"Pendataan","expires_at":(chrono::Utc::now()+chrono::Duration::hours(2)).to_rfc3339()}),403).await;
    f.send(
        "rts",
        json!({"rw_id":f.rw,"number":"02","start_on":"2026-01-01"}),
        403,
    )
    .await;
}
#[tokio::test]
async fn at_07_dua_penugasan() {
    use sea_orm::ConnectionTrait;
    let mut f = Fixture::new("ketua_rt").await;
    let second = Fixture::new("ketua_rt").await;
    f.owner
        .execute_raw(rukundata::sql!(
            "UPDATE assignments SET user_id=$1 WHERE id=$2",
            f.user,
            second.assignment
        ))
        .await
        .unwrap();
    f.login().await;
    let current = f.send("sessions/current", Value::Null, 200).await;
    assert!(current["active"].is_null());
    assert_eq!(current["contexts"].as_array().unwrap().len(), 2);
    f.send("dashboard", Value::Null, 403).await;
    f.send(
        "sessions/context",
        json!({"assignment_id":Uuid::new_v4()}),
        403,
    )
    .await;
    for (assignment, rt) in [(f.assignment, f.rt), (second.assignment, second.rt)] {
        f.send("sessions/context", json!({"assignment_id":assignment}), 200)
            .await;
        let r = f.send("rts", Value::Null, 200).await;
        assert_eq!(r["items"].as_array().unwrap().len(), 1);
        assert_eq!(r["items"][0]["id"], rt.to_string());
    }
}
#[tokio::test]
async fn at_07_scope() {
    use sea_orm::ConnectionTrait;
    let mut f = Fixture::new("ketua_rt").await;
    let other = Fixture::new("ketua_rt").await;
    let sibling = Uuid::new_v4();
    f.owner
        .execute_raw(rukundata::sql!(
            "INSERT INTO rts(id,rw_id,number,start_on) VALUES($1,$2,'02',current_date)",
            sibling,
            f.rw
        ))
        .await
        .unwrap();
    f.login().await;
    f.send(&format!("dashboard?rt_id={sibling}"), Value::Null, 404)
        .await;
    let data = f.send("rts", Value::Null, 200).await;
    assert_eq!(data["items"].as_array().unwrap().len(), 1);
    assert_eq!(data["items"][0]["id"], f.rt.to_string());
    f.send(&format!("dashboard?rt_id={}", other.rt), Value::Null, 404)
        .await;
}
