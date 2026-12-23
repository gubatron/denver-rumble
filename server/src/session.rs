// One browser's connection, from the title screen until it leaves.
use crate::Hub;
use crate::limits::{Pass, Verdict};
use crate::rooms::Room;
use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;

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
pub async fn session(h: Hub, s: WebSocket, mut pass: Pass) {
    let (mut tx, mut rx) = s.split();
    let mut me = None;
    let mut hero = 0;
    // Title screens watch the arena until they join something.
    let mut room = h.rooms.arena.clone();
    let mut frames = room.frames.subscribe();
    let mut list = h.rooms.list.subscribe();
    list.mark_changed();
    let (mut round, mut sent) = (0, 0);
    // The whole snapshot this browser has, and whether its page is out of sight.
    let (mut key, mut hidden) = (0, false);
    loop {
        tokio::select! {
            incoming = rx.next() => {
                // Too many messages: skip this one, or hang up when it does not stop.
                if let Some(Ok(_)) = incoming {
                    match pass.message(std::time::Instant::now()) {
                        Verdict::Keep => {}
                        Verdict::Skip if !matches!(incoming, Some(Ok(Message::Close(_)))) => continue,
                        _ => break,
                    }
                }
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
                        if text.as_str() == "hide" || text.as_str() == "show" {
                            hidden = text.as_str() == "hide";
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
                                    (round, sent, key) = (0, 0, 0);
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
            // Nobody looks at a title screen in a background tab.
            _ = frames.changed(), if me.is_some() || !hidden => {
                let frame = frames.borrow_and_update().clone();
                // Backfill late arrivals, then send only new decals, even if a snapshot was skipped.
                let send = async {
                    if key != frame.number {
                        key = frame.number;
                        tx.send(Message::Binary(frame.key)).await?;
                    }
                    if !frame.state.is_empty() {
                        tx.send(Message::Binary(frame.state)).await?;
                    }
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
