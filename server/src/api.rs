use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tower_http::services::{ServeDir, ServeFile};

use crate::lessons::Lesson;
use crate::runner::{self, Mode, Output};

struct App {
    lessons: Vec<Lesson>,
    root: PathBuf,
}

pub fn router(lessons: Vec<Lesson>, root: &Path) -> Router {
    let dist = root.join("web/dist");
    Router::new()
        .route("/api/lessons", get(list))
        .route("/api/run", post(run))
        .route("/api/search", get(search))
        .fallback_service(ServeDir::new(&dist).fallback(ServeFile::new(dist.join("index.html"))))
        .layer(DefaultBodyLimit::max(100 * 1024))
        .layer(middleware::from_fn(only_this_computer))
        .with_state(Arc::new(App { lessons, root: root.to_path_buf() }))
}

/// Other websites open in your browser must not be able to run code through
/// this server, so the request has to be for, and from, a localhost page.
async fn only_this_computer(request: Request, next: Next) -> Response {
    if is_local(request.headers()) {
        next.run(request).await
    } else {
        (StatusCode::FORBIDDEN, "Rustic only answers this computer.").into_response()
    }
}

fn is_local(headers: &HeaderMap) -> bool {
    let local = |value: &HeaderValue| {
        let value = value.to_str().unwrap_or_default();
        let host = value.strip_prefix("http://").unwrap_or(value);
        matches!(host.split(':').next(), Some("localhost" | "127.0.0.1"))
    };
    headers.get(header::HOST).is_some_and(local) && headers.get(header::ORIGIN).is_none_or(local)
}

async fn list(State(app): State<Arc<App>>) -> Json<Vec<Lesson>> {
    Json(app.lessons.clone())
}

#[derive(Deserialize)]
struct RunRequest {
    code: String,
    #[serde(default)]
    mode: Mode,
}

async fn run(Json(request): Json<RunRequest>) -> Result<Json<Output>, (StatusCode, String)> {
    runner::run(&request.code, request.mode)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Could not run rustc: {e}")))
}

#[derive(Deserialize)]
struct SearchRequest {
    q: String,
}
#[derive(Serialize)]
struct SearchHit {
    file: String,
    line: usize,
    /// The line cut into pieces; `true` marks a match. Saves JavaScript from
    /// dealing with byte offsets, which differ from its own string offsets.
    parts: Vec<(String, bool)>,
}
#[derive(Serialize)]
struct SearchResponse {
    hits: Vec<SearchHit>,
    total: usize,
    searched: usize,
    micros: u128,
}

/// Searches Rustic's own Rust code with the `seek` project.
async fn search(State(app): State<Arc<App>>, Query(request): Query<SearchRequest>) -> Result<Json<SearchResponse>, (StatusCode, String)> {
    let query = seek::Query::new(request.q.trim()).ok_or((StatusCode::BAD_REQUEST, "Type something to look for.".to_string()))?;
    let started = std::time::Instant::now();
    // File reading blocks, so it goes on a thread made for that.
    let root = app.root.clone();
    let report = tokio::task::spawn_blocking(move || seek::search(&root, &query, Some("rs")))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r.map_err(|e| e.to_string()))
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let micros = started.elapsed().as_micros();
    let mut hits = Vec::new();
    for file in &report.files {
        let name = file.path.strip_prefix(&app.root).unwrap_or(&file.path).display().to_string();
        for hit in &file.hits {
            let (mut parts, mut at) = (Vec::new(), 0);
            for r in &hit.ranges {
                parts.push((hit.text[at..r.start].to_string(), false));
                parts.push((hit.text[r.clone()].to_string(), true));
                at = r.end;
            }
            parts.push((hit.text[at..].to_string(), false));
            parts.retain(|(text, _)| !text.is_empty());
            hits.push(SearchHit { file: name.clone(), line: hit.line, parts });
        }
    }
    let total = hits.len();
    hits.truncate(200);
    Ok(Json(SearchResponse { hits, total, searched: report.searched, micros }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn send(request: axum::http::request::Builder, body: &str) -> (StatusCode, String) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let app = router(crate::lessons::load(&root.join("lessons")).unwrap(), root);
        let response = app.oneshot(request.body(Body::from(body.to_string())).unwrap()).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }
    fn run_request() -> axum::http::request::Builder {
        Request::post("/api/run").header("content-type", "application/json")
    }
    const CODE: &str = r#"{"code":"fn main() { println!(\"hi\"); }"}"#;

    #[tokio::test]
    async fn runs_code_for_the_local_page() {
        let (status, body) = send(run_request().header("host", "localhost:4500").header("origin", "http://localhost:4500"), CODE).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains(r#""stdout":"hi\n""#), "{body}");
    }

    #[tokio::test]
    async fn refuses_other_websites() {
        for (host, origin) in [("localhost:4500", "https://evil.example"), ("evil.example", "http://localhost:4500"), ("localhost:4500", "null"), ("localhost.evil.example", "http://localhost:4500")] {
            let (status, _) = send(run_request().header("host", host).header("origin", origin), CODE).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{host} {origin}");
        }
        let plain = Request::post("/api/run").header("host", "localhost:4500").header("content-type", "text/plain");
        assert_eq!(send(plain, CODE).await.0, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn searches_its_own_code() {
        let (status, body) = send(Request::get("/api/search?q=fn%20main").header("host", "localhost"), "").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("lessons/01-hello-world.rs"));
        assert_eq!(send(Request::get("/api/search?q=").header("host", "localhost"), "").await.0, StatusCode::BAD_REQUEST);
    }
}
