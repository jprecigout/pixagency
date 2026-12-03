//! Static files of the web interface, embedded in the binary.

use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

/// Files of the `assets/` folder.
///
/// In release builds they are compiled into the binary, so the Docker image
/// ships a single executable. In debug builds they are read from disk, which
/// allows editing the interface without recompiling.
#[derive(RustEmbed)]
#[folder = "assets/"]
struct Assets;

/// Default document served for `/`.
const INDEX: &str = "index.html";

/// Only same-origin resources: defence in depth against injected content.
const CONTENT_SECURITY_POLICY: &str =
    "default-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

/// Serves the requested asset (`index.html` for `/`), `404` when unknown and
/// `405` for any method other than `GET` or `HEAD`.
pub(crate) async fn serve(method: Method, uri: Uri) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            [(header::ALLOW, HeaderValue::from_static("GET, HEAD"))],
        )
            .into_response();
    }
    let path = match uri.path().trim_start_matches('/') {
        "" => INDEX,
        other => other,
    };
    let Some(file) = Assets::get(path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    (
        [
            (header::CONTENT_TYPE, mime.as_ref().to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            (
                header::CONTENT_SECURITY_POLICY,
                CONTENT_SECURITY_POLICY.to_owned(),
            ),
            // Revalidate on each load so a new release is picked up at once.
            (header::CACHE_CONTROL, "no-cache".to_owned()),
        ],
        file.data,
    )
        .into_response()
}
