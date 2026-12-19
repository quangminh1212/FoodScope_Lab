//! FoodScope Lab web server binary. The routes, limits and headers live in the library crate so
//! that the integration tests serve the same stack.

use std::net::SocketAddr;

use foodscope::limits::{LimitedListener, Limits};

const DEFAULT_PORT: u16 = 8810;

/// Resolves when Ctrl+C or (on Unix) SIGTERM arrives, so in-flight requests can finish.
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        } else {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

fn port_from_env() -> u16 {
    std::env::var("PORT")
        .ok()
        .and_then(|p| p.trim().parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // Validate the embedded data, configuration and generated feeds before accepting traffic.
    foodscope::init();

    // Render every response once and keep it in memory. Nothing listens until this has finished.
    let cache =
        match foodscope::prerender::build(&foodscope::app(), foodscope::prerender::BOOT).await {
            Ok(cache) => cache,
            Err(e) => {
                eprintln!("prerender failed: {e}");
                std::process::exit(1);
            }
        };
    println!("{}", cache.stats.summary());

    let addr = SocketAddr::from(([127, 0, 0, 1], port_from_env()));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("cannot bind {addr}: {e}");
            std::process::exit(1);
        }
    };
    let listener = LimitedListener::new(listener, &Limits::default());
    println!("foodscope listening on http://{addr}");
    if let Err(e) = axum::serve(listener, foodscope::app_with_cache(cache))
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        eprintln!("server error: {e}");
        std::process::exit(1);
    }
}
