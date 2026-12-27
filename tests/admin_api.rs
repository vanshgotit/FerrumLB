use std::sync::Arc;

use bytes::Bytes;
use http_body_util::{BodyExt, Empty, Full};
use hyper::{Method, Request, StatusCode};
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use ferrumlb::admin::AdminServer;
use ferrumlb::backend::BackendPool;
use ferrumlb::config::{AdminConfig, BackendConfig, Config, LoggingConfig, ReliabilityConfig, ServerConfig};

#[tokio::test]
async fn admin_api_manages_backends_and_reports_health() {
    let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let admin_addr = probe.local_addr().unwrap();
    drop(probe);

    let cfg = Config {
        server: ServerConfig {
            listen: "127.0.0.1:8080".parse().unwrap(),
            mode: "tcp".into(),
            strategy: "round_robin".into(),
            worker_threads: 0,
        },
        logging: LoggingConfig::default(),
        reliability: ReliabilityConfig::default(),
        admin: AdminConfig {
            listen: Some(admin_addr),
        },
        security: Default::default(),
        backends: vec![BackendConfig {
            id: "b1".into(),
            address: "127.0.0.1:9001".parse().unwrap(),
            weight: 1,
        }],
    };

    let pool = BackendPool::from_configs(&cfg.backends);
    let admin = AdminServer::new(admin_addr, pool.clone(), Arc::new(cfg));

    let (tx, rx) = oneshot::channel::<()>();
    let handle = tokio::spawn(async move {
        let _ = admin
            .serve(async {
                let _ = rx.await;
            })
            .await;
    });

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let client = Client::builder(TokioExecutor::new()).build_http::<Full<Bytes>>();

    // GET /health
    let health_resp = client
        .request(
            Request::builder()
                .method(Method::GET)
                .uri(format!("http://{admin_addr}/health"))
                .body(Full::new(Bytes::new()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(health_resp.status(), StatusCode::OK);

    // POST /backends
    let add_resp = client
        .request(
            Request::builder()
                .method(Method::POST)
                .uri(format!("http://{admin_addr}/backends"))
                .body(Full::new(Bytes::from(
                    r#"{"id":"b2","address":"127.0.0.1:9002","weight":2}"#,
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(add_resp.status(), StatusCode::CREATED);
    assert_eq!(pool.len(), 2);

    // DELETE /backends/b1
    let del_resp = client
        .request(
            Request::builder()
                .method(Method::DELETE)
                .uri(format!("http://{admin_addr}/backends/b1"))
                .body(Full::new(Bytes::new()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_resp.status(), StatusCode::OK);
    assert_eq!(pool.len(), 1);

    // GET /config
    let cfg_resp = client
        .request(
            Request::builder()
                .method(Method::GET)
                .uri(format!("http://{admin_addr}/config"))
                .body(Full::new(Bytes::new()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cfg_resp.status(), StatusCode::OK);
    let _ = cfg_resp.into_body().collect().await.unwrap();

    let _ = Empty::<Bytes>::new();
    let _ = tx.send(());
    let _ = handle.await;
}
