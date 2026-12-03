//! Local HTTP + WebSocket server the overlay page talks to.
//! Same routes as main/src/server.ts, proxy.ts and file-uploads.ts, so the
//! Vue renderer works unchanged.

use crate::bus::{Bus, Ev};
use crate::files;
use axum::body::{Body, Bytes};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use axum::Router;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

const PROXY_HOSTS: &[&str] = &[
    "www.pathofexile.com",
    "ru.pathofexile.com",
    "pathofexile.tw",
    "poe.kakaogames.com",
    "jp.pathofexile.com",
    "de.pathofexile.com",
    "es.pathofexile.com",
    "br.pathofexile.com",
    "fr.pathofexile.com",
    "poe.ninja",
    "www.poeprices.info",
    "api.exiledexchange2.dev",
];
const MAX_UPLOAD: usize = 16_000_000;

/// Serves the built renderer (embedded in the exe by Tauri).
pub type AssetFn = Arc<dyn Fn(&str) -> Option<(Vec<u8>, String)> + Send + Sync>;

#[derive(Clone)]
pub struct Srv {
    pub bus: Arc<Bus>,
    pub http: reqwest::Client,
    pub assets: AssetFn,
    pub version: String,
}

pub async fn start(srv: Srv, port: u16) -> std::io::Result<u16> {
    let app = Router::new()
        .route("/events", get(events))
        .route("/config", get(config))
        .route("/uploads/{name}", get(upload_get).post(upload_post))
        .route("/proxy/{*rest}", any(proxy))
        .fallback(static_file)
        .layer(DefaultBodyLimit::max(MAX_UPLOAD))
        .with_state(srv);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let port = listener.local_addr()?.port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Ok(port)
}

async fn static_file(State(srv): State<Srv>, req: Request) -> Response {
    let path = match req.uri().path() {
        "/" => "/index.html",
        p => p,
    };
    match (srv.assets)(path) {
        Some((bytes, mime)) => ([(header::CONTENT_TYPE, mime)], bytes).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn config(State(srv): State<Srv>) -> Response {
    axum::Json(json!({
        "version": srv.version,
        // fork does not auto-update from upstream releases
        "updater": { "state": "update-not-available", "checkedAt": now_ms() },
        "contents": files::load_config(),
    }))
    .into_response()
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Rejects anything that is not a plain file name (no traversal out of the uploads dir).
fn safe_name(name: &str) -> Option<&str> {
    let ok = !name.is_empty()
        && !name.contains(['/', '\\', ':'])
        && !name.contains("..");
    ok.then_some(name)
}

async fn upload_get(Path(name): Path<String>) -> Response {
    let Some(name) = safe_name(&name) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    match tokio::fs::read(files::uploads_dir().join(name)).await {
        Ok(bytes) => bytes.into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn upload_post(Path(name): Path<String>, body: Bytes) -> Response {
    if safe_name(&name).is_none() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let ext = std::path::Path::new(&name)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let filename = format!("{:x}{ext}", md5::compute(&body));
    let dir = files::uploads_dir();
    let res = async {
        tokio::fs::create_dir_all(&dir).await?;
        tokio::fs::write(dir.join(&filename), &body).await
    }
    .await;
    match res {
        Ok(()) => axum::Json(json!({ "name": filename })).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn proxy(
    State(srv): State<Srv>,
    Path(rest): Path<String>,
    method: Method,
    headers: HeaderMap,
    req: Request,
) -> Response {
    let host = rest.split('/').next().unwrap_or("");
    if !PROXY_HOSTS.contains(&host) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    let url = format!("https://{rest}{query}");
    let body = match axum::body::to_bytes(req.into_body(), MAX_UPLOAD).await {
        Ok(b) => b,
        Err(_) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
    };

    let mut out = reqwest::header::HeaderMap::new();
    for (k, v) in headers.iter() {
        let k = k.as_str();
        if k.starts_with("sec-") || matches!(k, "host" | "origin" | "content-length" | "referer") {
            continue;
        }
        if let (Ok(k), Ok(v)) = (
            reqwest::header::HeaderName::from_bytes(k.as_bytes()),
            reqwest::header::HeaderValue::from_bytes(v.as_bytes()),
        ) {
            out.insert(k, v);
        }
    }
    let method = reqwest::Method::from_bytes(method.as_str().as_bytes()).unwrap_or(reqwest::Method::GET);

    match srv.http.request(method, &url).headers(out).body(body).send().await {
        Ok(res) => {
            let status = StatusCode::from_u16(res.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
            let mut builder = Response::builder().status(status);
            for (k, v) in res.headers() {
                // body is streamed through unchanged, so content-encoding stays valid
                if k.as_str() == "transfer-encoding" {
                    continue;
                }
                if let Ok(v) = HeaderValue::from_bytes(v.as_bytes()) {
                    builder = builder.header(k.as_str(), v);
                }
            }
            builder
                .body(Body::from_stream(res.bytes_stream()))
                .unwrap_or_else(|_| StatusCode::BAD_GATEWAY.into_response())
        }
        Err(e) => {
            srv.bus.log(format!("error [proxy] {e} ({host})"));
            StatusCode::BAD_GATEWAY.into_response()
        }
    }
}

static NEXT_CLIENT: AtomicU64 = AtomicU64::new(1);

async fn events(State(srv): State<Srv>, ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(move |socket| client(srv.bus, socket))
}

async fn client(bus: Arc<Bus>, socket: WebSocket) {
    let id = NEXT_CLIENT.fetch_add(1, Ordering::Relaxed);
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    bus.add_client(id, tx);

    let writer = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sink.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = stream.next().await {
        let Message::Text(text) = msg else { continue };
        let Ok(ev) = serde_json::from_str::<Value>(&text) else { continue };
        let name = ev["name"].as_str().unwrap_or_default().to_string();
        if name == "CLIENT->MAIN::used-recently" {
            bus.mark_active(id);
        }
        let _ = bus.core.send(Ev::Client(name, ev["payload"].clone()));
    }

    writer.abort();
    bus.remove_client(id);
}

#[cfg(test)]
mod tests {
    use super::safe_name;

    #[test]
    fn upload_names_cannot_escape_dir() {
        assert_eq!(safe_name("abc.png"), Some("abc.png"));
        assert_eq!(safe_name("../config.json"), None);
        assert_eq!(safe_name("a\\b.png"), None);
        assert_eq!(safe_name("C:x"), None);
        assert_eq!(safe_name(""), None);
    }
}
