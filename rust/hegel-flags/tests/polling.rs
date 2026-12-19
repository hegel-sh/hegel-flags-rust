#![cfg(feature = "http")]
use hegel_flags::*;
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::mpsc,
    time::advance,
};
const BODY: &str = include_str!("fixtures/flags.json");
fn builder() -> ClientBuilder {
    Client::builder(format!(
        "hegel_sdk_{}{}dsytdh",
        "0".repeat(26),
        "a".repeat(52)
    ))
    .poll_interval(Duration::from_secs(1))
    .refresh_when_stale()
}
async fn server(script: Vec<(u16, &'static str)>) -> (Client, mpsc::UnboundedReceiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        for (code, body) in script {
            let (mut s, _) = listener.accept().await.unwrap();
            let mut bytes = vec![];
            let mut buf = [0; 1024];
            while !bytes.ends_with(b"\r\n\r\n") {
                let n = s.read(&mut buf).await.unwrap();
                if n == 0 {
                    return;
                }
                bytes.extend_from_slice(&buf[..n])
            }
            let request = String::from_utf8(bytes).unwrap().to_lowercase();
            assert!(request.starts_with("get /sdk/v1/ruleset "));
            assert!(request.contains("authorization: bearer hegel_sdk_"));
            assert!(request.contains("accept: application/vnd.hegel.flags.v1+json"));
            let retry = if code == 429 {
                "Retry-After: 60\r\n"
            } else {
                ""
            };
            let response=format!("HTTP/1.1 {code} Test\r\nContent-Length: {}\r\nETag: \"v1-1\"\r\n{retry}Connection: close\r\n\r\n{body}",body.len());
            s.write_all(response.as_bytes()).await.unwrap();
            tx.send(request).unwrap();
        }
    });
    (builder().base_url(url).build().unwrap(), rx)
}
async fn settle() {
    for _ in 0..100 {
        tokio::task::yield_now().await
    }
}
#[tokio::test]
async fn revalidation_errors_and_refusal_preserve_the_snapshot() {
    let (c, mut requests) = server(vec![
        (200, BODY),
        (304, ""),
        (503, ""),
        (200, "bad"),
        (401, ""),
        (200, BODY),
    ])
    .await;
    let initial = c.wait_until_ready(Duration::from_secs(3)).await;
    assert!(matches!(initial, Readiness::Ready { .. }));
    requests.recv().await.unwrap();
    tokio::time::pause();
    for i in 0..4 {
        advance(Duration::from_secs(11)).await;
        settle().await;
        let request = requests.recv().await.unwrap();
        assert!(request.contains("if-none-match: \"v1-1\""));
        settle().await;
        if i == 0 {
            assert_ne!(initial, c.readiness())
        }
        assert!(!c.bool_variation("checkout", &Context::new("a").unwrap(), true));
    }
    assert_eq!(c.readiness(), Readiness::Refused);
    advance(Duration::from_secs(500)).await;
    settle().await;
    assert!(requests.try_recv().is_err());
    c.close().await;
}
#[tokio::test]
async fn retry_after_is_honoured() {
    let (c, mut requests) = server(vec![(429, ""), (200, BODY)]).await;
    requests.recv().await.unwrap();
    settle().await;
    tokio::time::pause();
    advance(Duration::from_secs(55)).await;
    settle().await;
    assert!(requests.try_recv().is_err());
    advance(Duration::from_secs(6)).await;
    settle().await;
    requests.recv().await.unwrap();
    settle().await;
    assert!(matches!(c.readiness(), Readiness::Ready { .. }));
    c.close().await;
}
#[tokio::test]
async fn evaluations_never_wait_and_dropping_the_last_clone_cancels_io() {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let c = builder()
        .base_url(format!("http://{}", l.local_addr().unwrap()))
        .build()
        .unwrap();
    let (mut s, _) = l.accept().await.unwrap();
    let ctx = Context::new("a").unwrap();
    assert!(c.bool_variation("checkout", &ctx, true));
    assert_eq!(c.readiness(), Readiness::NotReady);
    drop(c);
    let mut bytes = vec![];
    tokio::time::timeout(Duration::from_secs(2), s.read_to_end(&mut bytes))
        .await
        .unwrap()
        .unwrap();
}
#[test]
fn a_runtime_and_an_explicit_secure_endpoint_are_required() {
    assert!(matches!(builder().build(), Err(BuildError::InvalidUrl)));
    assert!(matches!(
        builder().base_url("http://example.com").build(),
        Err(BuildError::InvalidUrl)
    ));
    assert!(matches!(
        builder().base_url("https://example.com").build(),
        Err(BuildError::NoRuntime)
    ));
}
