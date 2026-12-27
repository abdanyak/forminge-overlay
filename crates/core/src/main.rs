use forminge_core::{default_data_dir, init_context, run_server};
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,piratetok_live_rs=warn")),
        )
        .init();

    let data_dir = default_data_dir();
    let ctx = init_context(data_dir);
    let port = match std::env::var("FORMINGE_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
    {
        Some(p) => p,
        None => ctx.config.read().await.server_port,
    };

    let dist_dir = std::env::var("FORMINGE_DIST_DIR")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            let candidate = PathBuf::from("dist");
            candidate.is_dir().then_some(candidate)
        });

    if let Err(e) = run_server(ctx, port, dist_dir).await {
        tracing::error!("Server stopped with error: {e}");
        std::process::exit(1);
    }
}
