use crate::errors::*;
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit,
    aead::{Aead, AeadCore},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use totp_rs::{Algorithm, Secret, TOTP};
use uuid::Uuid;

pub fn hash(input: impl AsRef<[u8]>) -> Vec<u8> {
    Sha256::digest(input).to_vec()
}
pub fn random() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}
fn cipher() -> Result<ChaCha20Poly1305> {
    let key =
        hex::decode(std::env::var("DATA_KEY").map_err(|_| INTERNAL)?).map_err(|_| INTERNAL)?;
    ChaCha20Poly1305::new_from_slice(&key).map_err(|_| INTERNAL)
}
pub fn seal(s: &str) -> Result<Vec<u8>> {
    let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
    let mut bytes = nonce.to_vec();
    bytes.extend(
        cipher()?
            .encrypt(&nonce, s.as_bytes())
            .map_err(|_| INTERNAL)?,
    );
    Ok(bytes)
}
pub fn open(bytes: Vec<u8>) -> Result<String> {
    let (nonce, body) = bytes.split_at_checked(12).ok_or(INTERNAL)?;
    String::from_utf8(
        cipher()?
            .decrypt(nonce.into(), body)
            .map_err(|_| INTERNAL)?,
    )
    .map_err(|_| INTERNAL)
}
pub fn password(v: &Value) -> Result<String> {
    v["password"]
        .as_str()
        .filter(|s| s.len() <= 512 && !s.is_empty())
        .map(str::to_owned)
        .ok_or(INVALID)
}
pub async fn encode(pass: String) -> Result<String> {
    if pass.trim().chars().count() < 12 {
        return Err(Error(
            422,
            "SHORT",
            "Gunakan kata sandi minimal 12 karakter.",
        ));
    }
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(pass.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|p| p.to_string())
            .map_err(|_| INTERNAL)
    })
    .await
    .map_err(|_| INTERNAL)?
}
pub async fn verify(pass: String, encoded: String) -> Result<()> {
    tokio::task::spawn_blocking(move || {
        let parsed = PasswordHash::new(&encoded).map_err(|_| AUTH)?;
        Argon2::default()
            .verify_password(pass.as_bytes(), &parsed)
            .map_err(|_| AUTH)
    })
    .await
    .map_err(|_| INTERNAL)?
}
pub fn generator(seed: &str, email: &str) -> Result<TOTP> {
    TOTP::new(
        Algorithm::SHA1,
        6,
        0,
        30,
        Secret::Encoded(seed.into())
            .to_bytes()
            .map_err(|_| INTERNAL)?,
        Some("RukunData".into()),
        email.replace(':', "_"),
    )
    .map_err(|_| INTERNAL)
}
pub fn otp(encrypted: Vec<u8>, code: &str) -> Result<i64> {
    let now = chrono::Utc::now().timestamp() as u64;
    if code.len() != 6 || !generator(&open(encrypted)?, "pengurus")?.check(code, now) {
        return Err(Error(
            401,
            "OTP",
            "Kode tidak sesuai. Gunakan kode terbaru dari autentikator.",
        ));
    }
    Ok((now / 30) as i64)
}
