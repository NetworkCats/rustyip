use std::path::PathBuf;

use axum::ServiceExt as _;
use tokio_util::sync::CancellationToken;
use tracing::info;
use tracing_subscriber::EnvFilter;

use rustyip::{config, db, handlers, routes, updater};

mod alloc;

#[global_allocator]
static GLOBAL: alloc::Allocator = alloc::Allocator;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("error")),
        )
        .init();

    let config = config::Config::from_env()?;
    let db_path = PathBuf::from(config.db_path);

    // Create shared DB in an empty (not-yet-loaded) state so the server can
    // start immediately and respond to health checks while the database is
    // still being downloaded on first deploy.
    let shared_db = if db_path.exists() {
        db::new_shared(db::load_db(&db_path)?)
    } else {
        info!("database file not found, server will start while download proceeds");
        db::new_empty()
    };

    let cancel = CancellationToken::new();

    let state = handlers::AppState {
        db: shared_db.clone(),
        site_domain: config.site_domain.into(),
        ipv4_domain: config.ipv4_domain.into(),
        dev_mode: config.dev_mode,
    };

    let app = routes::build_router(state);

    let listener = tokio::net::TcpListener::bind(config.listen_addr).await?;

    let background = async {
        if !db::is_ready(&shared_db) {
            let init = updater::init_db(&shared_db, &db_path, &config.db_update_url);
            let Some(result) = cancel.run_until_cancelled(init).await else {
                return Ok(());
            };
            result?;
        }
        updater::run_updater(
            shared_db,
            db_path,
            config.db_update_url,
            config.db_update_time_utc,
            config.db_update_interval_hours,
            cancel.clone(),
        )
        .await;
        Ok(())
    };

    let server = async {
        info!("listening on {}", config.listen_addr);
        let result = axum::serve(listener, app.into_make_service())
            .with_graceful_shutdown(shutdown_signal())
            .await;
        cancel.cancel();
        result.map_err(Box::<dyn std::error::Error + Send + Sync>::from)
    };

    tokio::try_join!(server, background)?;
    info!("shutdown complete");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for ctrl+c");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => info!("received SIGINT, shutting down"),
        () = terminate => info!("received SIGTERM, shutting down"),
    }
}
