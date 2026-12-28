use rukundata::migration::Migrator;
use sea_orm::Database;
use sea_orm_migration::MigratorTrait;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = std::env::args().nth(1).unwrap_or_else(|| "serve".into());
    let profile = std::env::var("RD_PROFILE").unwrap_or_else(|_| "local".into());
    let file = match profile.as_str() {
        "local" => ".env",
        "test" => ".env.test",
        "e2e" => ".env.e2e",
        _ => return Err("Profil lokal tidak dikenal".into()),
    };
    dotenvy::from_filename(file).ok();
    if std::env::var("APP_ENV")? != profile {
        return Err("Profil tidak cocok".into());
    }
    if cmd == "migrate" {
        let url = std::env::var("MIGRATION_URL")?;
        if !url.ends_with(&format!("/rd_{profile}")) {
            return Err("Hanya migrasi lokal".into());
        }
        let db = Database::connect(url).await?;
        Migrator::up(&db, None).await?;
        println!("Migrasi selesai ({profile})");
        return Ok(());
    }
    let url = std::env::var("DATABASE_URL")?;
    if !url.ends_with(&format!("/rd_{profile}"))
        || !matches!(
            std::env::var("APP_ORIGIN")?.as_str(),
            "http://localhost:5173" | "https://localhost"
        )
    {
        return Err("Gunakan konfigurasi lokal".into());
    }
    match cmd.as_str() {
        "bootstrap" => {
            let email = std::env::args().nth(2).ok_or("Isi alamat email uji")?;
            let email = rukundata::validators::email(&serde_json::json!({"email":email}))
                .map_err(|e| e.2)?;
            let db = Database::connect(url).await?;
            rukundata::services::mail::bootstrap(&db, &email)
                .await
                .map_err(|e| e.2)?;
            println!("Undangan dibuat. Periksa kotak surat lokal privat.");
        }
        "serve" => {
            let app = rukundata::app::router().await?;
            let bind = if std::env::var("RD_CONTAINER").as_deref() == Ok("1") {
                "0.0.0.0:5150"
            } else {
                "127.0.0.1:5150"
            };
            let listener = tokio::net::TcpListener::bind(bind).await?;
            println!("API lokal aktif di {bind}");
            axum::serve(listener, app).await?;
        }
        _ => return Err("Perintah tidak dikenal".into()),
    }
    Ok(())
}
