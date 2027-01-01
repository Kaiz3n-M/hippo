//! MCP over streamable HTTP, so several agents (or another machine) can share
//! one hippo process.
//!
//! Loopback by default. Memories are personal, so listening on any other
//! address requires a bearer token.

use crate::mcp::Hippo;
use anyhow::{Result, bail};
use axum::Router;
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::IntoResponse;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use std::net::SocketAddr;

pub async fn serve(hippo: Hippo, addr: SocketAddr, token: Option<String>) -> Result<()> {
    let token = token.filter(|t| !t.trim().is_empty());
    let mut config = StreamableHttpServerConfig::default();
    if !addr.ip().is_loopback() {
        if token.is_none() {
            bail!("refusing to listen on {addr} without a token: set HIPPO_TOKEN (or --token)");
        }
        // Reachable by name from elsewhere; the token is the protection.
        config = config.disable_allowed_hosts();
    }
    let service: StreamableHttpService<Hippo, LocalSessionManager> =
        StreamableHttpService::new(move || Ok(hippo.for_client()), Default::default(), config);
    let mut router = Router::new().route_service("/mcp", service);
    if let Some(t) = token {
        let expected = format!("Bearer {t}");
        router = router.layer(middleware::from_fn(move |req: Request, next: Next| {
            let ok = req
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| constant_time_eq(v.as_bytes(), expected.as_bytes()));
            async move {
                if ok {
                    next.run(req).await
                } else {
                    (StatusCode::UNAUTHORIZED, "missing or wrong token").into_response()
                }
            }
        }));
    }
    let listener = tokio::net::TcpListener::bind(addr).await?;
    eprintln!("hippo-mem: MCP over HTTP at http://{}/mcp", listener.local_addr()?);
    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
