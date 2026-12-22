mod game;
use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderValue, header},
    response::IntoResponse,
    routing::get,
};
use futures_util::{SinkExt, StreamExt};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};
#[derive(Clone, Default)]
struct Frame {
    state: axum::extract::ws::Utf8Bytes,
    round: u64,
    stains: Arc<Vec<rumble_sim::Stain>>,
    expired: usize,
}
#[derive(Clone)]
struct Hub {
    game: Arc<Mutex<game::Game>>,
    frames: watch::Receiver<Frame>,
}
async fn ws(State(h): State<Hub>, socket: WebSocketUpgrade) -> impl IntoResponse {
    socket
        .max_message_size(512)
        .max_frame_size(512)
        .on_upgrade(move |s| session(h, s))
}
async fn session(mut h: Hub, s: WebSocket) {
    let (mut tx, mut rx) = s.split();
    let mut me = None;
    let (mut round, mut sent) = (0, 0);
    loop {
        tokio::select! {
            incoming = rx.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        if let Some(id) = me {
                            if let Ok(cmd) = serde_json::from_str(&text) {
                                h.game.lock().unwrap().input(id,cmd);
                            }
                        } else if let Some(name) = text.strip_prefix("join:") {
                            me = h.game.lock().unwrap().join(name);
                            let result = me.map_or("full".into(), |id| format!("id:{id}"));
                            if tx.send(Message::Text(result.into())).await.is_err(){ break; }
                        }
                    }
                    None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                    _ => {}
                }
            }
            _ = h.frames.changed() => {
                let frame = h.frames.borrow_and_update().clone();
                // Backfill late arrivals, then send only new decals, even if a snapshot was skipped.
                let send = async {
                    tx.send(Message::Text(frame.state)).await?;
                    if round!=frame.round {round=frame.round;sent=0;}
                    // Indices count every mark this round, including the expired ones.
                    let total=frame.expired+frame.stains.len();
                    if total>sent {
                        let fresh=&frame.stains[sent.saturating_sub(frame.expired)..];
                        let delta=serde_json::to_string(fresh).unwrap();
                        tx.send(Message::Text(format!("stains:{delta}").into())).await?;
                        sent=total;
                    }
                    Ok::<(),axum::Error>(())
                };
                if !matches!(tokio::time::timeout(std::time::Duration::from_secs(3),send).await,Ok(Ok(()))) {
                    break;
                }
            }
        }
    }
    if let Some(id) = me {
        h.game.lock().unwrap().leave(id)
    }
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
    let game = Arc::new(Mutex::new(game::Game::with_level(
        bots,
        rumble_sim::Level::Mall,
    )));
    let (tx, frames) = watch::channel(Frame {
        state: "{}".into(),
        ..Default::default()
    });
    let hub = Hub {
        game: game.clone(),
        frames,
    };
    let simulation = tokio::spawn(async move {
        let mut timer = tokio::time::interval(std::time::Duration::from_nanos(
            1_000_000_000 / rumble_sim::HZ as u64,
        ));
        timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            timer.tick().await;
            let mut g = game.lock().unwrap();
            g.tick();
            // The tick stands still during intermission, so alternate on its countdown.
            if (g.s.tick + g.s.pause) % 2 == 0 {
                tx.send_replace(Frame {
                    state: serde_json::to_string(&g.s).unwrap().into(),
                    round: g.round,
                    stains: g.stains.clone(),
                    expired: g.expired,
                });
            }
        }
    });
    let web = std::env::var_os("RUMBLE_WEB")
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../web").into());
    let app = Router::new()
        .route("/ws", get(ws))
        .fallback_service(ServeDir::new(web))
        // Browsers must ask before reusing a file, or a refresh keeps the old client.
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ))
        .with_state(hub);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    let at = listener.local_addr().unwrap();
    println!("Denver Rumble http://127.0.0.1:{}/", at.port());
    if let (true, Some(ip)) = (at.ip().is_unspecified(), lan_address()) {
        println!(
            "Phones and computers on this Wi-Fi: http://{ip}:{}/",
            at.port()
        );
    }
    // A dead simulation would leave a frozen page online. Exit instead.
    tokio::select! {
        served = axum::serve(listener, app) => served.unwrap(),
        stopped = simulation => stopped.unwrap(),
    }
}
