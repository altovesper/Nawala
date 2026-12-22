//! `nawala-api [serve|migrate|seed]`. Configuration comes from the
//! environment; see `.env.example`.

use std::process::ExitCode;

use nawala_api::{Config, MIGRATOR, app, seed};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("nawala_api=info,tower_http=info")),
        )
        .init();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!("{err}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let command = std::env::args().nth(1).unwrap_or_else(|| "serve".into());
    let config = Config::from_env()?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;
    match command.as_str() {
        "migrate" => {
            MIGRATOR.run(&pool).await?;
            tracing::info!("migrations applied");
        }
        "seed" => {
            MIGRATOR.run(&pool).await?;
            let report = seed::run(&pool).await?;
            // Keys are shown once and never stored in clear.
            println!(
                "Seeded organisation {} and project {}.",
                report.org_id, report.project_id
            );
            println!("Demo API keys (shown once):");
            for key in &report.keys {
                println!(
                    "  {:<16} {:<8} {}",
                    key.display_name,
                    format!("{:?}", key.role).to_lowercase(),
                    key.token
                );
            }
        }
        "serve" => {
            let listener = tokio::net::TcpListener::bind(config.bind).await?;
            tracing::info!(addr = %config.bind, "listening; docs at /docs");
            axum::serve(listener, app(pool, &config))
                .with_graceful_shutdown(async {
                    let _ = tokio::signal::ctrl_c().await;
                })
                .await?;
        }
        other => return Err(format!("unknown command {other:?}; use serve, migrate or seed").into()),
    }
    Ok(())
}
