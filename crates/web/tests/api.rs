//! Integration tests of the HTTP router, wired with the in-memory adapters.

#![allow(clippy::unwrap_used, missing_docs)]

use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use pixagency_application::SessionService;
use pixagency_infrastructure::{InMemorySessionRepository, SystemClock};
use pixagency_web::{router, AppState};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

fn app_with(capacity: usize, shutdown: CancellationToken) -> Router {
    let service = SessionService::new(
        Arc::new(InMemorySessionRepository::new()),
        Arc::new(SystemClock),
        NonZeroUsize::new(capacity).unwrap(),
    );
    router(AppState {
        service: Arc::new(service),
        shutdown,
    })
}

fn app() -> Router {
    app_with(16, CancellationToken::new())
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Vec<u8>) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, body.to_vec())
}

fn get(path: &str) -> Request<Body> {
    Request::get(path).body(Body::empty()).unwrap()
}

fn put_session(id: &str, body: Value) -> Request<Body> {
    put_raw(id, body.to_string())
}

fn put_raw(id: &str, body: String) -> Request<Body> {
    Request::put(format!("/api/sessions/{id}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

/// Reads SSE frames until `count` events (separated by a blank line) arrived.
async fn read_events(body: &mut Body, count: usize) -> Vec<String> {
    let mut text = String::new();
    while text.matches("\n\n").count() < count {
        let frame = tokio::time::timeout(Duration::from_secs(2), body.frame())
            .await
            .expect("sse event expected")
            .unwrap()
            .unwrap();
        if let Ok(data) = frame.into_data() {
            text.push_str(std::str::from_utf8(&data).unwrap());
        }
    }
    text.split("\n\n")
        .filter(|event| !event.is_empty())
        .map(str::to_owned)
        .collect()
}

#[tokio::test]
async fn health_is_ok() {
    let (status, body) = send(&app(), get("/api/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["status"],
        "ok"
    );
}

#[tokio::test]
async fn reported_session_is_listed() {
    let app = app();
    let (status, _) = send(
        &app,
        put_session("s1", json!({"name": "Demo", "status": "running"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = send(&app, get("/api/sessions")).await;
    assert_eq!(status, StatusCode::OK);
    let sessions: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(sessions[0]["id"], "s1");
    assert_eq!(sessions[0]["status"], "running");
}

#[tokio::test]
async fn invalid_name_is_unprocessable() {
    let (status, _) = send(
        &app(),
        put_session("s1", json!({"name": " ", "status": "running"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn malformed_body_returns_json_error() {
    let (status, body) = send(
        &app(),
        put_session("s1", json!({"name": "x", "status": "dancing"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(serde_json::from_slice::<Value>(&body).unwrap()["error"].is_string());

    let (status, body) = send(&app(), put_raw("s1", "{not json".to_owned())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(serde_json::from_slice::<Value>(&body).unwrap()["error"].is_string());
}

#[tokio::test]
async fn forbidden_transition_is_conflict() {
    let app = app();
    send(
        &app,
        put_session("s1", json!({"name": "Demo", "status": "completed"})),
    )
    .await;
    let (status, body) = send(
        &app,
        put_session("s1", json!({"name": "Demo", "status": "running"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(serde_json::from_slice::<Value>(&body).unwrap()["error"].is_string());
}

#[tokio::test]
async fn repeating_a_terminal_report_is_idempotent() {
    let app = app();
    let done = json!({"name": "Demo", "status": "completed"});
    send(&app, put_session("s1", done.clone())).await;
    let (status, _) = send(&app, put_session("s1", done)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn index_and_scripts_are_served() {
    let app = app();
    let response = app.clone().oneshot(get("/")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "text/html");
    assert!(response
        .headers()
        .contains_key(header::CONTENT_SECURITY_POLICY));

    let (status, _) = send(&app, get("/js/main.js")).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send(&app, get("/missing.txt")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let post = Request::post("/").body(Body::empty()).unwrap();
    let (status, _) = send(&app, post).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn events_stream_starts_with_resync_then_sends_sessions() {
    let app = app();
    let response = app.clone().oneshot(get("/api/events")).await.unwrap();
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/event-stream"
    );
    let mut body = response.into_body();

    send(
        &app,
        put_session("s1", json!({"name": "Demo", "status": "waiting"})),
    )
    .await;

    let events = read_events(&mut body, 2).await;
    assert!(events[0].starts_with("event: resync"));
    assert!(events[1].starts_with("event: session"));
    let data = events[1]
        .lines()
        .find_map(|l| l.strip_prefix("data: "))
        .unwrap();
    let event: Value = serde_json::from_str(data).unwrap();
    assert_eq!(event["type"], "upserted");
    assert_eq!(event["session"]["status"], "waiting");
}

#[tokio::test]
async fn lagging_client_is_asked_to_resync() {
    let app = app_with(1, CancellationToken::new());
    let response = app.clone().oneshot(get("/api/events")).await.unwrap();
    let mut body = response.into_body();

    // Capacity 1: the first reports overflow the buffer before the client reads.
    for status in ["starting", "running", "waiting"] {
        send(
            &app,
            put_session("s1", json!({"name": "Demo", "status": status})),
        )
        .await;
    }

    let events = read_events(&mut body, 3).await;
    assert!(events[0].starts_with("event: resync"));
    assert!(events[1].starts_with("event: resync"));
    assert!(events[2].contains("\"waiting\""));
}

#[tokio::test]
async fn events_stream_ends_on_shutdown() {
    let shutdown = CancellationToken::new();
    let response = app_with(16, shutdown.clone())
        .oneshot(get("/api/events"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // Without cancellation the body would never complete.
    shutdown.cancel();
    let body = tokio::time::timeout(Duration::from_secs(2), response.into_body().collect()).await;
    assert!(
        body.is_ok(),
        "sse stream must end once shutdown is cancelled"
    );
}
