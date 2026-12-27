use std::net::SocketAddr;
use std::sync::Arc;

use bytes::Bytes;
use http_body_util::{BodyExt, Empty, Full};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::client::legacy::Client;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use ferrumlb::backend::BackendPool;
use ferrumlb::balancer::RoundRobin;
use ferrumlb::config::BackendConfig;
use ferrumlb::proxy::HttpProxy;

async fn spawn_http_backend(tag: &'static str) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                break;
            };
            let io = TokioIo::new(stream);
            tokio::spawn(async move {
                let svc = service_fn(move |req: Request<hyper::body::Incoming>| async move {
                    let body = format!("{tag}:{}", req.uri().path());
                    Ok::<_, hyper::Error>(Response::new(Full::new(Bytes::from(body))))
                });
                let _ = http1::Builder::new().serve_connection(io, svc).await;
            });
        }
    });

    addr
}

#[tokio::test]
async fn http_proxy_forwards_and_streams_responses() {
    let b1 = spawn_http_backend("b1").await;
    let b2 = spawn_http_backend("b2").await;

    let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = probe.local_addr().unwrap();
    drop(probe);

    let pool = BackendPool::from_configs(&[
        BackendConfig {
            id: "b1".into(),
            address: b1,
            weight: 1,
        },
        BackendConfig {
            id: "b2".into(),
            address: b2,
            weight: 1,
        },
    ]);
    let strategy = Arc::new(RoundRobin::new());
    let proxy = HttpProxy::new(proxy_addr, pool, strategy);

    let (tx, rx) = oneshot::channel::<()>();
    let proxy_handle = tokio::spawn(async move {
        let _ = proxy
            .serve(async {
                let _ = rx.await;
            })
            .await;
    });

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let client = Client::builder(TokioExecutor::new()).build_http::<Empty<Bytes>>();
    let mut responses = Vec::new();

    for path in ["/hello", "/world"] {
        let uri: hyper::Uri = format!("http://{proxy_addr}{path}").parse().unwrap();
        let resp = client.get(uri).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        responses.push(String::from_utf8_lossy(&bytes).to_string());
    }

    assert_eq!(responses, vec!["b1:/hello", "b2:/world"]);

    let _ = tx.send(());
    let _ = proxy_handle.await;
}
