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
use pixagency_web::{router, AccessToken, AppState};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

fn app_with(capacity: usize, shutdown: CancellationToken) -> Router {
    app_full(capacity, shutdown, None)
}

fn app_full(capacity: usize, shutdown: CancellationToken, token: Option<&str>) -> Router {
    let service = SessionService::new(
        Arc::new(InMemorySessionRepository::new()),
        Arc::new(SystemClock),
        NonZeroUsize::new(capacity).unwrap(),
    );
    router(AppState {
        service: Arc::new(service),
        shutdown,
        write_token: token.and_then(AccessToken::new),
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
        put_session("s1", json!({"name": "Demo", "status": "failed"})),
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

    // Logo of the header and favicon.
    for path in ["/logo.svg", "/favicon.svg"] {
        let response = app.clone().oneshot(get(path)).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/svg+xml");
    }

    let response = app
        .clone()
        .oneshot(get("/apple-touch-icon.png"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");

    // The pixel font is vendored, served from the same origin (CSP).
    let response = app
        .clone()
        .oneshot(get("/fonts/press-start-2p.woff2"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "font/woff2");
    let (status, _) = send(&app, get("/fonts/space-grotesk-700.woff2")).await;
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

fn post_hook(body: Value, bearer: Option<&str>) -> Request<Body> {
    let mut request = Request::post("/api/hooks").header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = bearer {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    request.body(Body::from(body.to_string())).unwrap()
}

fn hook_body(event: &str) -> Value {
    json!({
        "session_id": "1a2b3c4d-0000-4000-8000-000000000000",
        "transcript_path": "/tmp/t.jsonl",
        "cwd": "/home/me/pixagency",
        "permission_mode": "default",
        "hook_event_name": event,
        "notification_type": "permission_prompt",
        "tool_input": {"command": "ls"}
    })
}

#[tokio::test]
async fn hooks_update_sessions_and_answer_no_content() {
    let app = app();
    let (status, body) = send(&app, post_hook(hook_body("SessionStart"), None)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty(), "claude code expects an empty 2xx body");
    send(&app, post_hook(hook_body("Notification"), None)).await;

    let (_, body) = send(&app, get("/api/sessions")).await;
    let sessions: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(sessions[0]["name"], "pixagency · 1a2b3c4d");
    assert_eq!(sessions[0]["status"], "waiting");
}

#[tokio::test]
async fn ignored_or_rejected_hooks_still_succeed() {
    let app = app();
    let (status, _) = send(&app, post_hook(hook_body("PreCompact"), None)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let mut invalid = hook_body("Stop");
    invalid["session_id"] = json!("bad id!");
    let (status, _) = send(&app, post_hook(invalid, None)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, body) = send(&app, get("/api/sessions")).await;
    assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), json!([]));
}

#[tokio::test]
async fn unreadable_hook_is_a_json_error() {
    let (status, body) = send(&app(), post_hook(json!({"cwd": "/x"}), None)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(serde_json::from_slice::<Value>(&body).unwrap()["error"].is_string());
}

#[tokio::test]
async fn write_routes_require_the_token_when_configured() {
    let app = app_full(16, CancellationToken::new(), Some("s3cret"));

    let (status, _) = send(&app, post_hook(hook_body("SessionStart"), None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(&app, post_hook(hook_body("SessionStart"), Some("wrong"))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(
        &app,
        put_session("s1", json!({"name": "x", "status": "running"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send(&app, post_hook(hook_body("SessionStart"), Some("s3cret"))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Reads stay open.
    let (status, _) = send(&app, get("/api/sessions")).await;
    assert_eq!(status, StatusCode::OK);
}
