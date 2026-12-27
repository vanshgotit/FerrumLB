use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

use ferrumlb::backend::BackendPool;
use ferrumlb::balancer::RoundRobin;
use ferrumlb::config::BackendConfig;
use ferrumlb::proxy::TcpProxy;

async fn spawn_echo_backend(tag: &'static str) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut buf = [0u8; 256];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                if n > 0 {
                    let mut resp = format!("{tag}:").into_bytes();
                    resp.extend_from_slice(&buf[..n]);
                    let _ = stream.write_all(&resp).await;
                }
            });
        }
    });
    addr
}

#[tokio::test]
async fn tcp_proxy_forwards_round_robin() {
    let b1 = spawn_echo_backend("b1").await;
    let b2 = spawn_echo_backend("b2").await;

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
    let proxy = TcpProxy::new(proxy_addr, pool, strategy);

    let (tx, rx) = oneshot::channel::<()>();
    let proxy_handle = tokio::spawn(async move {
        let _ = proxy
            .serve(async {
                let _ = rx.await;
            })
            .await;
    });

    // Give the listener a brief moment to bind.
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let mut responses = Vec::new();
    for _ in 0..2 {
        let mut client = TcpStream::connect(proxy_addr).await.unwrap();
        client.write_all(b"ping").await.unwrap();
        let mut buf = [0u8; 64];
        let n = client.read(&mut buf).await.unwrap();
        responses.push(String::from_utf8_lossy(&buf[..n]).to_string());
    }

    assert_eq!(responses, vec!["b1:ping", "b2:ping"]);

    let _ = tx.send(());
    let _ = proxy_handle.await;
}
