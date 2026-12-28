use crate::{controllers::akses, migration::Migrator};
use loco_rs::{
    Result,
    app::{AppContext, Hooks},
    boot::{self, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    environment::Environment,
    prelude::{Queue, Routes},
    task::Tasks,
};
use std::path::Path;
pub struct App;
#[async_trait::async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        "rukundata"
    }
    async fn boot(mode: StartMode, env: &Environment, config: Config) -> Result<BootResult> {
        boot::create_app::<Self, Migrator>(mode, env, config).await
    }
    fn routes(_: &AppContext) -> AppRoutes {
        AppRoutes::empty()
            .add_route(Routes::new().get("/api/health/ready", akses::ready))
            .add_route(akses::routes())
    }
    async fn connect_workers(_: &AppContext, _: &Queue) -> Result<()> {
        Ok(())
    }
    fn register_tasks(_: &mut Tasks) {}
    async fn truncate(_: &AppContext) -> Result<()> {
        Err(loco_rs::Error::Message("Truncate dinonaktifkan".into()))
    }
    async fn seed(_: &AppContext, _: &Path) -> Result<()> {
        Err(loco_rs::Error::Message("Gunakan undangan".into()))
    }
}
pub async fn router() -> Result<axum::Router> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL diperlukan");
    let config = serde_json::from_value(serde_json::json!({
    "logger":{"enable":false,"level":"warn","format":"compact"},
    "workers":{"mode":"ForegroundBlocking"},"server":{"port":5150,"host":"http://localhost","binding":"127.0.0.1"},
    "database":{"uri":url,"enable_logging":false,"min_connections":1,"max_connections":10,"connect_timeout":5000,"idle_timeout":30000}
    }))?;
    let boot = App::boot(StartMode::ServerOnly, &Environment::Development, config).await?;
    Ok(boot
        .router
        .expect("Router Loco")
        .layer(axum::extract::DefaultBodyLimit::max(16384))
        .layer(axum::middleware::from_fn(crate::middleware::protect)))
}
