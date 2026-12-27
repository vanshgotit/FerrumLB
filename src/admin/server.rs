use std::net::SocketAddr;
use std::sync::Arc;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use serde::Serialize;
use tokio::net::TcpListener;
use tracing::{debug, error, info};

use crate::backend::BackendPool;
use crate::config::{BackendConfig, Config};
use crate::error::Result;
use crate::metrics::MetricsCollector;

#[derive(Serialize)]
struct BackendStatus {
    id: String,
    address: SocketAddr,
    weight: u32,
    healthy: bool,
    available: bool,
    active_connections: usize,
    response_time_us: u64,
}

/// Control plane HTTP Admin API server for dynamic backend management and inspection.
pub struct AdminServer {
    listen_addr: SocketAddr,
    pool: BackendPool,
    config: Arc<Config>,
    metrics: Arc<MetricsCollector>,
}

impl AdminServer {
    pub fn new(listen_addr: SocketAddr, pool: BackendPool, config: Arc<Config>) -> Self {
        Self {
            listen_addr,
            pool,
            config,
            metrics: Arc::new(MetricsCollector::new()),
        }
    }

    /// Binds the Admin API listener and serves requests until `shutdown` resolves.
    pub async fn serve<F>(self, shutdown: F) -> Result<()>
    where
        F: std::future::Future<Output = ()>,
    {
        let listener = TcpListener::bind(self.listen_addr).await?;
        info!(listen = %self.listen_addr, "Admin API listening");

        tokio::pin!(shutdown);

        loop {
            tokio::select! {
                _ = &mut shutdown => {
                    info!("Admin API shutting down");
                    break;
                }
                accept_res = listener.accept() => {
                    match accept_res {
                        Ok((stream, client_addr)) => {
                            let io = TokioIo::new(stream);
                            let pool = self.pool.clone();
                            let config = Arc::clone(&self.config);
                            let metrics = Arc::clone(&self.metrics);

                            tokio::spawn(async move {
                                let svc = service_fn(move |req| {
                                    handle_admin(
                                        req,
                                        pool.clone(),
                                        Arc::clone(&config),
                                        Arc::clone(&metrics),
                                    )
                                });

                                if let Err(err) = http1::Builder::new()
                                    .serve_connection(io, svc)
                                    .await
                                {
                                    debug!(client = %client_addr, error = %err, "Admin API connection closed");
                                }
                            });
                        }
                        Err(err) => {
                            error!(error = %err, "failed to accept Admin API connection");
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

async fn handle_admin(
    req: Request<Incoming>,
    pool: BackendPool,
    config: Arc<Config>,
    metrics: Arc<MetricsCollector>,
) -> std::result::Result<Response<Full<Bytes>>, hyper::Error> {
    let method = req.method().clone();
    let path = req.uri().path().to_string();

    match (method, path.as_str()) {
        (Method::GET, "/health") => Ok(json_response(StatusCode::OK, r#"{"status":"ok"}"#)),
        (Method::GET, "/backends") => {
            let list: Vec<BackendStatus> = pool
                .all()
                .into_iter()
                .map(|b| BackendStatus {
                    id: b.id.clone(),
                    address: b.address,
                    weight: b.weight,
                    healthy: b.is_healthy(),
                    available: b.is_available(),
                    active_connections: b.active_connections(),
                    response_time_us: b.response_time_us(),
                })
                .collect();
            let body = serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string());
            Ok(json_response(StatusCode::OK, body))
        }
        (Method::POST, "/backends") => {
            let bytes = req.into_body().collect().await?.to_bytes();
            match serde_json::from_slice::<BackendConfig>(&bytes) {
                Ok(cfg) => {
                    if pool.add_backend(&cfg) {
                        Ok(json_response(
                            StatusCode::CREATED,
                            format!(r#"{{"added":"{}"}}"#, cfg.id),
                        ))
                    } else {
                        Ok(json_response(
                            StatusCode::CONFLICT,
                            format!(r#"{{"error":"backend '{}' already exists"}}"#, cfg.id),
                        ))
                    }
                }
                Err(err) => Ok(json_response(
                    StatusCode::BAD_REQUEST,
                    format!(r#"{{"error":"{err}"}}"#),
                )),
            }
        }
        (Method::DELETE, p) if p.starts_with("/backends/") => {
            let id = p.trim_start_matches("/backends/");
            if pool.remove_backend(id) {
                Ok(json_response(
                    StatusCode::OK,
                    format!(r#"{{"removed":"{id}"}}"#),
                ))
            } else {
                Ok(json_response(
                    StatusCode::NOT_FOUND,
                    format!(r#"{{"error":"backend '{id}' not found"}}"#),
                ))
            }
        }
        (Method::GET, "/metrics") | (Method::GET, "/prometheus") => {
            let body = metrics.render(&pool);
            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("content-type", "text/plain; version=0.0.4")
                .body(Full::new(Bytes::from(body)))
                .unwrap())
        }
        (Method::GET, "/config") => {
            let body = serde_json::to_string(config.as_ref()).unwrap_or_else(|_| "{}".to_string());
            Ok(json_response(StatusCode::OK, body))
        }
        _ => Ok(json_response(
            StatusCode::NOT_FOUND,
            r#"{"error":"not found"}"#,
        )),
    }
}

fn json_response(status: StatusCode, body: impl Into<Bytes>) -> Response<Full<Bytes>> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(Full::new(body.into()))
        .unwrap()
}
