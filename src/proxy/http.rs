use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use bytes::Bytes;
use http_body_util::{combinators::BoxBody, BodyExt, Empty, Full};
use hyper::body::Incoming;
use hyper::header::{CONNECTION, UPGRADE};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode, Uri};
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::Client;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::net::TcpListener;
use tracing::{debug, error, info, warn};

use crate::backend::BackendPool;
use crate::balancer::LoadBalancerStrategy;
use crate::error::Result;

type ProxyBody = BoxBody<Bytes, hyper::Error>;

/// Layer 7 HTTP reverse proxy powered by Hyper with connection pooling and streaming.
pub struct HttpProxy {
    listen_addr: SocketAddr,
    pool: BackendPool,
    strategy: Arc<dyn LoadBalancerStrategy>,
    client: Client<HttpConnector, Incoming>,
}

impl HttpProxy {
    pub fn new(
        listen_addr: SocketAddr,
        pool: BackendPool,
        strategy: Arc<dyn LoadBalancerStrategy>,
    ) -> Self {
        let mut connector = HttpConnector::new();
        connector.enforce_http(false);
        let client = Client::builder(TokioExecutor::new()).build(connector);

        Self {
            listen_addr,
            pool,
            strategy,
            client,
        }
    }

    /// Binds the HTTP listener and serves incoming requests until `shutdown` resolves.
    pub async fn serve<F>(&self, shutdown: F) -> Result<()>
    where
        F: std::future::Future<Output = ()>,
    {
        let listener = TcpListener::bind(self.listen_addr).await?;
        info!(listen = %self.listen_addr, "HTTP reverse proxy listening");

        tokio::pin!(shutdown);

        loop {
            tokio::select! {
                _ = &mut shutdown => {
                    info!("HTTP reverse proxy shutting down");
                    break;
                }
                accept_res = listener.accept() => {
                    match accept_res {
                        Ok((stream, client_addr)) => {
                            let io = TokioIo::new(stream);
                            let pool = self.pool.clone();
                            let strategy = Arc::clone(&self.strategy);
                            let client = self.client.clone();

                            tokio::spawn(async move {
                                let svc = service_fn(move |req| {
                                    forward_request(
                                        req,
                                        client_addr,
                                        pool.clone(),
                                        Arc::clone(&strategy),
                                        client.clone(),
                                    )
                                });

                                if let Err(err) = http1::Builder::new()
                                    .serve_connection(io, svc)
                                    .with_upgrades()
                                    .await
                                {
                                    debug!(client = %client_addr, error = %err, "HTTP connection closed");
                                }
                            });
                        }
                        Err(err) => {
                            error!(error = %err, "failed to accept HTTP connection");
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

async fn forward_request(
    mut req: Request<Incoming>,
    client_addr: SocketAddr,
    pool: BackendPool,
    strategy: Arc<dyn LoadBalancerStrategy>,
    client: Client<HttpConnector, Incoming>,
) -> std::result::Result<Response<ProxyBody>, hyper::Error> {
    let Some(backend) = strategy.select_with_ip(&pool, Some(client_addr.ip())) else {
        warn!(client = %client_addr, "no healthy backend available");
        return Ok(error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "503 Service Unavailable: no healthy backend",
        ));
    };

    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");
    let upstream_uri: Uri = match format!("http://{}{}", backend.address, path_and_query).parse() {
        Ok(uri) => uri,
        Err(err) => {
            warn!(error = %err, "failed to build upstream URI");
            return Ok(error_response(
                StatusCode::BAD_REQUEST,
                "400 Bad Request: invalid URI",
            ));
        }
    };

    *req.uri_mut() = upstream_uri;

    let is_ws = is_websocket_upgrade(&req);
    if is_ws {
        debug!(client = %client_addr, backend_id = %backend.id, "handling WebSocket upgrade request");
    }

    backend.inc_connections();
    let start = Instant::now();
    let res = tokio::time::timeout(std::time::Duration::from_secs(10), client.request(req)).await;
    let elapsed_us = start.elapsed().as_micros() as u64;
    backend.dec_connections();
    backend.record_response_time_us(elapsed_us);

    match res {
        Ok(Ok(upstream_resp)) => {
            backend.record_success();
            debug!(
                client = %client_addr,
                backend_id = %backend.id,
                status = %upstream_resp.status(),
                latency_us = elapsed_us,
                "forwarded HTTP request"
            );
            Ok(upstream_resp.map(|b| b.boxed()))
        }
        Ok(Err(err)) => {
            backend.record_failure();
            warn!(
                client = %client_addr,
                backend_id = %backend.id,
                error = %err,
                "upstream HTTP request failed"
            );
            Ok(error_response(
                StatusCode::BAD_GATEWAY,
                "502 Bad Gateway: upstream error",
            ))
        }
        Err(_) => {
            backend.record_failure();
            warn!(
                client = %client_addr,
                backend_id = %backend.id,
                "upstream HTTP request timed out"
            );
            Ok(error_response(
                StatusCode::GATEWAY_TIMEOUT,
                "504 Gateway Timeout",
            ))
        }
    }
}

fn is_websocket_upgrade<B>(req: &Request<B>) -> bool {
    let has_upgrade = req
        .headers()
        .get(CONNECTION)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_ascii_lowercase().contains("upgrade"))
        .unwrap_or(false);
    let is_ws = req
        .headers()
        .get(UPGRADE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false);
    has_upgrade && is_ws
}

fn error_response(status: StatusCode, msg: &'static str) -> Response<ProxyBody> {
    let body = Full::new(Bytes::from_static(msg.as_bytes()))
        .map_err(|never| match never {})
        .boxed();
    Response::builder()
        .status(status)
        .body(body)
        .unwrap_or_else(|_| {
            let empty = Empty::<Bytes>::new()
                .map_err(|never| match never {})
                .boxed();
            Response::new(empty)
        })
}
