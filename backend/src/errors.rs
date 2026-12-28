use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use uuid::Uuid;
#[derive(Debug)]
pub struct Error(pub u16, pub &'static str, pub &'static str);
pub type Result<T> = std::result::Result<T, Error>;
pub const INVALID: Error = Error(422, "INVALID", "Periksa kembali isian Anda.");
pub const DENIED: Error = Error(
    403,
    "DENIED",
    "Anda tidak memiliki izin untuk tindakan ini.",
);
pub const MISSING: Error = Error(404, "NOT_FOUND", "Data tidak ditemukan di wilayah aktif.");
pub const EXPIRED: Error = Error(
    401,
    "SESSION_EXPIRED",
    "Sesi berakhir. Silakan masuk kembali.",
);
pub const CONFLICT: Error = Error(
    409,
    "CONFLICT",
    "Data sudah berubah. Muat ulang untuk memeriksa versi terbaru.",
);
pub const INTERNAL: Error = Error(
    503,
    "UNAVAILABLE",
    "Layanan belum tersedia. Coba lagi sebentar lagi.",
);
pub const LINK: Error = Error(
    410,
    "LINK_EXPIRED",
    "Tautan sudah kedaluwarsa atau pernah dipakai.",
);
pub const AUTH: Error = Error(401, "AUTH", "Email, kata sandi, atau kode tidak sesuai.");
impl From<sea_orm::DbErr> for Error {
    fn from(e: sea_orm::DbErr) -> Self {
        match e.sql_err() {
            Some(sea_orm::SqlErr::UniqueConstraintViolation(_)) => Error(
                409,
                "DUPLICATE",
                "Data sudah terdaftar. Periksa daftar sebelumnya.",
            ),
            Some(sea_orm::SqlErr::ForeignKeyConstraintViolation(_)) => MISSING,
            _ => {
                #[cfg(debug_assertions)]
                if std::env::var("APP_ENV").as_deref() == Ok("test") {
                    eprintln!("Database error class: {:?}", e.sql_err())
                }
                INTERNAL
            }
        }
    }
}
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (
            StatusCode::from_u16(self.0).unwrap(),
            Json(json!({"code":self.1,"message":self.2,"request_id":Uuid::new_v4()})),
        )
            .into_response()
    }
}
