use argon2::{
    Argon2, PasswordHasher,
    password_hash::{SaltString, rand_core::OsRng},
};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit,
    aead::{Aead, AeadCore},
};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use serde_json::{Value, json};
use totp_rs::{Algorithm, Secret, TOTP};
use tower::ServiceExt;
use uuid::Uuid;

pub struct Fixture {
    pub app: Router,
    pub owner: DatabaseConnection,
    pub user: Uuid,
    pub rw: Uuid,
    pub rt: Uuid,
    pub assignment: Uuid,
    pub pass: String,
    pub email: String,
    pub otp: TOTP,
    pub cookie: String,
    pub csrf: String,
}
impl Fixture {
    pub async fn new(role: &str) -> Self {
        dotenvy::from_filename(".env.test").ok();
        let url = std::env::var("MIGRATION_URL").unwrap();
        assert!(url.ends_with("/rd_test"));
        assert_eq!(std::env::var("APP_ENV").unwrap(), "test");
        let owner = Database::connect(url).await.unwrap();
        let (user, rw, rt, assignment) = (
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
        );
        let pass = Uuid::new_v4().to_string();
        let email = format!("{user}@example.test");
        let otp = TOTP::new(
            Algorithm::SHA1,
            6,
            0,
            30,
            Secret::generate_secret().to_bytes().unwrap(),
            Some("RukunData".into()),
            email.clone(),
        )
        .unwrap();
        let password = Argon2::default()
            .hash_password(pass.as_bytes(), &SaltString::generate(&mut OsRng))
            .unwrap()
            .to_string();
        let cipher = ChaCha20Poly1305::new_from_slice(
            &hex::decode(std::env::var("DATA_KEY").unwrap()).unwrap(),
        )
        .unwrap();
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        let mut seed = nonce.to_vec();
        seed.extend(
            cipher
                .encrypt(&nonce, otp.get_secret_base32().as_bytes())
                .unwrap(),
        );
        let seed = hex::encode(seed);
        let selected = if role == "admin_rw" {
            "null".into()
        } else {
            format!("'{rt}'")
        };
        owner.execute_unprepared(&format!("INSERT INTO rws(id,village_code,number,name) VALUES ('{rw}','{rw}','11','Wilayah Uji');
 INSERT INTO rts(id,rw_id,number,start_on) VALUES ('{rt}','{rw}','01',current_date-1);
 INSERT INTO users(id,name,email_normalized,password_hash,mfa_ref) VALUES ('{user}','Pengurus Uji','{email}','{password}',decode('{seed}','hex'));
 INSERT INTO assignments(id,user_id,role,rw_id,rt_id,start_on) VALUES ('{assignment}','{user}','{role}','{rw}',{selected},current_date-1)")).await.unwrap();
        Self {
            owner,
            app: rukundata::app::router().await.unwrap(),
            user,
            rw,
            rt,
            assignment,
            pass,
            email,
            otp,
            cookie: String::new(),
            csrf: String::new(),
        }
    }
    pub async fn send(&mut self, path: &str, body: Value, status: u16) -> Value {
        let method = if body.is_null() { "GET" } else { "POST" };
        let req = Request::builder()
            .method(method)
            .uri(format!("/api/v1/{path}"))
            .header("origin", "http://localhost:5173")
            .header("content-type", "application/json")
            .header("cookie", &self.cookie)
            .header("x-csrf-token", &self.csrf)
            .header("if-match", "\"1\"")
            .header("idempotency-key", Uuid::new_v4().to_string())
            .body(Body::from(if body.is_null() {
                String::new()
            } else {
                body.to_string()
            }))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        if let Some(h) = res.headers().get("set-cookie") {
            self.cookie = h.to_str().unwrap().split(';').next().unwrap().into()
        }
        if let Some(h) = res.headers().get("x-csrf-token") {
            self.csrf = h.to_str().unwrap().to_owned()
        }
        let actual = res.status().as_u16();
        let out: Value =
            serde_json::from_slice(&to_bytes(res.into_body(), 2_000_000).await.unwrap())
                .unwrap_or(Value::Null);
        assert_eq!(actual, status, "{path} {:?}", out["code"]);
        out
    }
    pub async fn challenge(&mut self) -> Value {
        self.send(
            "sessions",
            json!({"email":self.email,"password":self.pass}),
            200,
        )
        .await
    }
    pub async fn login(&mut self) {
        let c = self.challenge().await;
        self.send(
            "sessions/mfa",
            json!({"challenge_id":c["challenge_id"],"otp":self.otp.generate_current().unwrap()}),
            200,
        )
        .await;
    }
    pub fn token(&self, email: &str) -> String {
        std::fs::read_dir(std::env::var("MAIL_DIR").unwrap())
            .unwrap()
            .flatten()
            .filter_map(|e| {
                let mail: Value = serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok()?;
                if mail["to"] != email {
                    return None;
                }
                Some((
                    e.metadata().unwrap().modified().unwrap(),
                    mail["url"].as_str()?.split_once('#')?.1.to_owned(),
                ))
            })
            .max()
            .unwrap()
            .1
    }
}
