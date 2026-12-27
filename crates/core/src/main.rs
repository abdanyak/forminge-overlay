use forminge_core::{default_data_dir, init_context, init_logging, run_server};
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let data_dir = default_data_dir();
    let _logs_dir = init_logging(&data_dir, "forminge-server");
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
