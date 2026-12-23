mod files;
mod game;
mod limits;
mod rooms;
mod session;
#[cfg(test)]
mod soak;
use axum::{
    Router,
    extract::{ConnectInfo, State, ws::WebSocketUpgrade},
    http::{HeaderMap, HeaderValue, header},
    middleware::from_fn_with_state,
    response::{IntoResponse, Response},
    routing::get,
    serve::ListenerExt,
};
use limits::Door;
use rooms::Rooms;
use std::{net::SocketAddr, sync::Arc};
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};
#[derive(Clone)]
struct Hub {
    rooms: Arc<Rooms>,
    /// Where other devices on this network find the server.
    lan: Arc<str>,
    door: Arc<Door>,
}
async fn ws(
    State(h): State<Hub>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    socket: WebSocketUpgrade,
) -> Response {
    let pass = match h.door.enter(peer.ip(), &headers) {
        Ok(pass) => pass,
        Err(refusal) => return refusal.into_response(),
    };
    socket
        .max_message_size(512)
        .max_frame_size(512)
        .on_upgrade(move |s| session::session(h, s, pass))
}
/// A whole number from the environment. A typing mistake must not quietly lift a limit.
fn number(name: &str, usual: usize) -> usize {
    std::env::var(name).map_or(usual, |x| {
        x.trim()
            .parse()
            .unwrap_or_else(|_| panic!("{name} must be a whole number, not {x:?}"))
    })
}
/// This computer's address on its network. Choosing a route sends nothing.
fn lan_address() -> Option<std::net::IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    Some(socket.local_addr().ok()?.ip())
}
#[tokio::main]
async fn main() {
    let addr = std::env::var("RUMBLE_ADDR").unwrap_or_else(|_| "0.0.0.0:8090".into());
    let bots = std::env::var("RUMBLE_BOTS")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(6);
    let rooms = Arc::new(Rooms::new(game::Game::with_level(
        bots,
        rumble_sim::Level::Mall,
    )));
    let running = rooms.clone();
    let simulation = tokio::spawn(async move {
        let mut timer = tokio::time::interval(std::time::Duration::from_nanos(
            1_000_000_000 / rumble_sim::HZ as u64,
        ));
        timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            running.tick(timer.tick().await.into_std());
        }
    });
    let web = std::env::var_os("RUMBLE_WEB")
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../web").into());
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    let at = listener.local_addr().unwrap();
    // Send small messages at once instead of waiting to fill a packet.
    let listener = listener.tap_io(|tcp| {
        let _ = tcp.set_nodelay(true);
    });
    let lan = match lan_address() {
        Some(ip) if at.ip().is_unspecified() => format!("http://{ip}:{}", at.port()),
        _ => String::new(),
    };
    let hub = Hub {
        rooms,
        lan: lan.as_str().into(),
        door: Door::new(
            number("RUMBLE_MAX_CONNECTIONS", 400),
            number("RUMBLE_PER_IP", 64),
            &std::env::var("RUMBLE_ORIGINS").unwrap_or_default(),
        ),
    };
    let app = Router::new()
        .route("/ws", get(ws))
        .fallback_service(ServeDir::new(web))
        .layer(from_fn_with_state(files::Copies::default(), files::pack))
        // Browsers must ask before reusing a file, or a refresh keeps the old client.
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ))
        .with_state(hub);
    println!("Denver Rumble http://127.0.0.1:{}/", at.port());
    if !lan.is_empty() {
        println!("Phones and computers on this Wi-Fi: {lan}/");
    }
    // A dead simulation would leave a frozen page online. Exit instead.
    tokio::select! {
        served = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        ) => served.unwrap(),
        stopped = simulation => stopped.unwrap(),
    }
}
