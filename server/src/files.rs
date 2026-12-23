// Sends the big text and code files compressed. Each is compressed once and kept until it
// changes on disk, so asking for them again and again costs nothing.
use axum::{
    body::{Body, Bytes, to_bytes},
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::Response,
};
use flate2::{Compression, write::GzEncoder};
use std::io::Write;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Sound and pictures are compressed already.
const FILES: [&str; 5] = [
    "/",
    "/index.html",
    "/style.css",
    "/pkg/rumble.js",
    "/pkg/rumble_bg.wasm",
];
#[derive(Default)]
pub struct Copy {
    /// Change time and size of the file this was made from.
    of: [Option<HeaderValue>; 2],
    gzip: Bytes,
}
pub type Copies = Arc<[Mutex<Copy>; FILES.len()]>;

fn takes_gzip(h: &HeaderMap) -> bool {
    h.get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .any(|v| {
            let (name, q) = v.split_once(';').unwrap_or((v, ""));
            let q = q
                .trim()
                .strip_prefix("q=")
                .map_or(Ok(1.), str::parse::<f32>);
            name.trim().eq_ignore_ascii_case("gzip") && q.is_ok_and(|q| q > 0.)
        })
}
pub async fn pack(State(copies): State<Copies>, req: Request, next: Next) -> Response {
    let Some(i) = FILES.iter().position(|f| *f == req.uri().path()) else {
        return next.run(req).await;
    };
    let wanted = req.method() == Method::GET
        && takes_gzip(req.headers())
        && !req.headers().contains_key(header::RANGE);
    let (mut head, mut body) = next.run(req).await.into_parts();
    head.headers
        .insert(header::VARY, HeaderValue::from_static("accept-encoding"));
    // "Not modified" passes through untouched.
    if wanted && head.status == StatusCode::OK {
        let of = [header::LAST_MODIFIED, header::CONTENT_LENGTH]
            .map(|name| head.headers.get(name).cloned());
        let mut copy = copies[i].lock().await;
        if copy.gzip.is_empty() || copy.of != of {
            let made = match to_bytes(body, usize::MAX).await {
                Ok(plain) => tokio::task::spawn_blocking(move || {
                    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
                    gz.write_all(&plain).and_then(|()| gz.finish())
                })
                .await
                .ok()
                .and_then(Result::ok),
                Err(_) => None,
            };
            let Some(gzip) = made else {
                head.status = StatusCode::INTERNAL_SERVER_ERROR;
                head.headers.remove(header::CONTENT_LENGTH);
                return Response::from_parts(head, Body::empty());
            };
            *copy = Copy {
                of,
                gzip: gzip.into(),
            };
        }
        head.headers.remove(header::ACCEPT_RANGES);
        head.headers
            .insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
        head.headers
            .insert(header::CONTENT_LENGTH, copy.gzip.len().into());
        body = copy.gzip.clone().into();
    }
    Response::from_parts(head, body)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gzip_is_sent_only_to_those_who_take_it() {
        let of = |v: &'static str| {
            takes_gzip(&HeaderMap::from_iter([(
                header::ACCEPT_ENCODING,
                HeaderValue::from_static(v),
            )]))
        };
        assert!(of("gzip, deflate, br") && of("br;q=1.0, GZIP;q=0.5"));
        assert!(!of("br") && !of("gzip;q=0") && !of("identity"));
        assert!(!takes_gzip(&HeaderMap::new()));
    }
}
