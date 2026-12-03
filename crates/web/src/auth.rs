//! Bearer token protecting the write routes.

use std::fmt;

use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use subtle::ConstantTimeEq;

use crate::AppState;

/// Secret shared with the clients allowed to write (hooks, scripts).
///
/// Implements the **Newtype** pattern: the secret is never printed (custom
/// `Debug`) and is only compared in constant time.
#[derive(Clone)]
pub struct AccessToken(String);

impl AccessToken {
    /// Wraps a token, trimmed so a stray space in a `.env` file does not
    /// cause baffling `401`s; returns `None` for an empty or blank value,
    /// which means "no authentication".
    pub fn new(value: impl AsRef<str>) -> Option<Self> {
        let value = value.as_ref().trim();
        (!value.is_empty()).then(|| Self(value.to_owned()))
    }

    /// Compares `candidate` with the token in constant time (`subtle`), so
    /// timing does not reveal how many leading bytes match. Only the length
    /// may leak, which is acceptable for a random token.
    fn matches(&self, candidate: &str) -> bool {
        self.0.as_bytes().ct_eq(candidate.as_bytes()).into()
    }
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AccessToken(***)")
    }
}

/// JSON body of a `401` response.
#[derive(Serialize)]
struct Unauthorized {
    error: &'static str,
}

/// Middleware rejecting requests without the expected `Authorization: Bearer`
/// header. Lets everything through when no token is configured.
pub(crate) async fn require_token(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let Some(token) = &state.write_token else {
        return next.run(request).await;
    };
    let provided = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(bearer_credentials);
    if provided.is_some_and(|candidate| token.matches(candidate)) {
        return next.run(request).await;
    }
    (
        StatusCode::UNAUTHORIZED,
        [(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"))],
        Json(Unauthorized {
            error: "missing or invalid bearer token",
        }),
    )
        .into_response()
}

/// Extracts the credentials of a `Bearer` authorization header; the scheme
/// name is case-insensitive (RFC 7235).
fn bearer_credentials(value: &str) -> Option<&str> {
    let (scheme, credentials) = value.split_once(' ')?;
    scheme
        .eq_ignore_ascii_case("bearer")
        .then(|| credentials.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_token_disables_authentication() {
        assert!(AccessToken::new("").is_none());
        assert!(AccessToken::new("  ").is_none());
        assert!(AccessToken::new(" s3cret\n").is_some_and(|t| t.matches("s3cret")));
    }

    #[test]
    fn bearer_scheme_is_case_insensitive() {
        assert_eq!(bearer_credentials("Bearer abc"), Some("abc"));
        assert_eq!(bearer_credentials("bearer abc"), Some("abc"));
        assert_eq!(bearer_credentials("Basic abc"), None);
        assert_eq!(bearer_credentials("Bearer"), None);
    }

    #[test]
    fn token_matches_only_exact_value() {
        let token = AccessToken::new("s3cret").expect("non-empty token");
        assert!(token.matches("s3cret"));
        assert!(!token.matches("s3cre"));
        assert!(!token.matches("s3cret!"));
        assert!(!token.matches("S3cret"));
        assert_eq!(format!("{token:?}"), "AccessToken(***)");
    }
}
