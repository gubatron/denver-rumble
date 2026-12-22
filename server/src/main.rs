mod game;
mod rooms;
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
use rooms::{Room, Rooms};
use std::sync::Arc;
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};
#[derive(Clone)]
struct Hub {
    rooms: Arc<Rooms>,
    /// Where other devices on this network find the server.
    lan: Arc<str>,
}
async fn ws(State(h): State<Hub>, socket: WebSocketUpgrade) -> impl IntoResponse {
    socket
        .max_message_size(512)
        .max_frame_size(512)
        .on_upgrade(move |s| session(h, s))
}
/// Answer a title screen: join the arena, open a campaign or join one by code.
fn admit(h: &Hub, text: &str) -> Result<Option<(Option<String>, Arc<Room>, u32)>, &'static str> {
    if let Some(name) = text.strip_prefix("join:") {
        let room = h.rooms.arena.clone();
        let id = room.game.lock().unwrap().join(name).ok_or("full")?;
        return Ok(Some((None, room, id)));
    }
    let Some((code, name)) = text.strip_prefix("coop:").and_then(|t| t.split_once(':')) else {
        return Ok(None);
    };
    let (code, room, id) = if code.is_empty() {
        h.rooms.open(name).ok_or("busy")?
    } else {
        h.rooms.join(code, name)?
    };
    Ok(Some((Some(code), room, id)))
}
async fn session(h: Hub, s: WebSocket) {
    let (mut tx, mut rx) = s.split();
    let mut me = None;
    let mut hero = 0;
    // Title screens watch the arena until they join something.
    let mut room = h.rooms.arena.clone();
    let mut frames = room.frames.subscribe();
    let mut list = h.rooms.list.subscribe();
    list.mark_changed();
    let (mut round, mut sent) = (0, 0);
    loop {
        tokio::select! {
            incoming = rx.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        if let Some(id) = me {
                            if text.as_str() == "start" {
                                room.game.lock().unwrap().begin(id);
                            } else if let Some(n) = text.strip_prefix("stage:") {
                                if let Ok(n) = n.parse() {
                                    room.game.lock().unwrap().travel(id, n);
                                }
                            } else if let Ok(cmd) = serde_json::from_str(&text) {
                                room.game.lock().unwrap().input(id,cmd);
                            }
                            continue;
                        }
                        if let Some(n) = text.strip_prefix("hero:") {
                            hero = n.parse().unwrap_or(0);
                            continue;
                        }
                        let reply = match admit(&h, &text) {
                            Ok(None) => continue,
                            Err(why) => why.to_owned(),
                            Ok(Some((code, joined, id))) => {
                                me = Some(id);
                                joined.game.lock().unwrap().dress(id, hero);
                                if let Some(code) = code {
                                    room = joined;
                                    frames = room.frames.subscribe();
                                    (round, sent) = (0, 0);
                                    let hello = format!("room:{code} {}", h.lan);
                                    if tx.send(Message::Text(hello.into())).await.is_err() { break; }
                                }
                                format!("id:{id}")
                            }
                        };
                        if tx.send(Message::Text(reply.into())).await.is_err(){ break; }
                    }
                    None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                    _ => {}
                }
            }
            _ = list.changed(), if me.is_none() => {
                let text = format!("rooms:{}", *list.borrow_and_update());
                if tx.send(Message::Text(text.into())).await.is_err() { break; }
            }
            _ = frames.changed() => {
                let frame = frames.borrow_and_update().clone();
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
        room.game.lock().unwrap().leave(id)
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
    let lan = match lan_address() {
        Some(ip) if at.ip().is_unspecified() => format!("http://{ip}:{}", at.port()),
        _ => String::new(),
    };
    let hub = Hub {
        rooms,
        lan: lan.as_str().into(),
    };
    let app = Router::new()
        .route("/ws", get(ws))
        .fallback_service(ServeDir::new(web))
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
        served = axum::serve(listener, app) => served.unwrap(),
        stopped = simulation => stopped.unwrap(),
    }
}
