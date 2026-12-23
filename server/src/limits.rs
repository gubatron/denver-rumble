// What one visitor may use, so that nobody can crowd out the others.
use axum::http::{HeaderMap, StatusCode, header};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A browser sends about 34 messages a second. This leaves room for slow networks that
/// deliver a few seconds of them at once.
const RATE: f32 = 120.;
const BURST: f32 = 240.;
/// Hang up on a connection that stays over the limit this long.
const PATIENCE: Duration = Duration::from_secs(5);

/// Counts the open connections.
pub struct Door {
    most: usize,
    each: usize,
    origins: Vec<String>,
    inside: Mutex<HashMap<IpAddr, usize>>,
}
impl Door {
    pub fn new(most: usize, each: usize, origins: &str) -> Arc<Self> {
        Arc::new(Self {
            most,
            each,
            origins: origins
                .split(',')
                .map(|o| o.trim().trim_end_matches('/').to_ascii_lowercase())
                .filter(|o| !o.is_empty())
                .collect(),
            inside: Mutex::default(),
        })
    }
    /// Let a visitor in, or say why not.
    pub fn enter(
        self: &Arc<Self>,
        peer: IpAddr,
        headers: &HeaderMap,
    ) -> Result<Pass, (StatusCode, &'static str)> {
        if !self.welcome(headers) {
            return Err((StatusCode::FORBIDDEN, "This page belongs to another site"));
        }
        let who = visitor(peer, headers);
        let mut inside = self.inside.lock().unwrap();
        if inside.values().sum::<usize>() >= self.most {
            return Err((StatusCode::SERVICE_UNAVAILABLE, "The server is full"));
        }
        if inside.get(&who).copied().unwrap_or(0) >= self.each {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                "Too many connections from your address",
            ));
        }
        *inside.entry(who).or_default() += 1;
        drop(inside);
        Ok(Pass {
            door: self.clone(),
            who,
            tokens: BURST,
            last: None,
            over: None,
        })
    }
    /// Browsers name the site a page came from. Another site's page may not use our visitors
    /// to connect. Programs that are not browsers send no origin.
    fn welcome(&self, headers: &HeaderMap) -> bool {
        let Some(origin) = headers.get(header::ORIGIN) else {
            return true;
        };
        let Ok(origin) = origin.to_str().map(str::to_ascii_lowercase) else {
            return false;
        };
        let host = headers.get(header::HOST).and_then(|h| h.to_str().ok());
        let ours = origin
            .split_once("://")
            .is_some_and(|(_, from)| host.is_some_and(|h| h.eq_ignore_ascii_case(from)));
        ours || self.origins.contains(&origin)
    }
}
/// The address to count. Cloudflare's tunnel runs on this computer and passes the visitor's
/// address in a header. From anywhere else that header could be made up.
fn visitor(peer: IpAddr, headers: &HeaderMap) -> IpAddr {
    let peer = peer.to_canonical();
    let told = headers
        .get("cf-connecting-ip")
        .filter(|_| peer.is_loopback())
        .and_then(|h| h.to_str().ok()?.trim().parse::<IpAddr>().ok());
    match told.unwrap_or(peer).to_canonical() {
        // One home or phone owns a whole /64 and can use any address in it.
        IpAddr::V6(ip) if !ip.is_loopback() => {
            IpAddr::V6(Ipv6Addr::from_bits(ip.to_bits() >> 64 << 64))
        }
        ip => ip,
    }
}
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Keep,
    Skip,
    Close,
}
/// Held by a connection for as long as it is open. Dropping it frees the place.
pub struct Pass {
    door: Arc<Door>,
    who: IpAddr,
    tokens: f32,
    last: Option<Instant>,
    /// Since when this connection has been sending too much.
    over: Option<Instant>,
}
impl Pass {
    /// Ask before handling a message from the browser.
    pub fn message(&mut self, now: Instant) -> Verdict {
        let passed = now.duration_since(self.last.replace(now).unwrap_or(now));
        self.tokens = (self.tokens + passed.as_secs_f32() * RATE).min(BURST);
        if self.tokens >= BURST / 4. {
            self.over = None;
        }
        if self.tokens >= 1. {
            self.tokens -= 1.;
            return Verdict::Keep;
        }
        if now.duration_since(*self.over.get_or_insert(now)) < PATIENCE {
            Verdict::Skip
        } else {
            Verdict::Close
        }
    }
}
impl Drop for Pass {
    fn drop(&mut self) {
        let mut inside = self.door.inside.lock().unwrap();
        if let Some(n) = inside.get_mut(&self.who) {
            *n -= 1;
            if *n == 0 {
                inside.remove(&self.who);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }
    fn with(pairs: &[(&'static str, &str)]) -> HeaderMap {
        pairs
            .iter()
            .map(|(k, v)| (k.parse().unwrap(), v.parse().unwrap()))
            .collect()
    }
    fn refused(d: &Arc<Door>, who: &str) -> Option<u16> {
        d.enter(ip(who), &HeaderMap::new())
            .err()
            .map(|e| e.0.as_u16())
    }
    #[test]
    fn places_are_counted_and_freed() {
        let d = Door::new(3, 2, "");
        let none = HeaderMap::new();
        let a = d.enter(ip("10.0.0.1"), &none).ok().unwrap();
        let _b = d.enter(ip("10.0.0.1"), &none).ok().unwrap();
        assert_eq!(refused(&d, "10.0.0.1"), Some(429));
        let c = d.enter(ip("10.0.0.2"), &none).ok().unwrap();
        assert_eq!(refused(&d, "10.0.0.3"), Some(503));
        drop(a);
        assert_eq!(refused(&d, "10.0.0.1"), None);
        drop(c);
        assert_eq!(d.inside.lock().unwrap().len(), 1, "empty entries go away");
    }
    #[test]
    fn only_the_local_tunnel_may_name_the_visitor() {
        let h = with(&[("cf-connecting-ip", "203.0.113.9")]);
        assert_eq!(visitor(ip("127.0.0.1"), &h), ip("203.0.113.9"));
        assert_eq!(visitor(ip("::ffff:127.0.0.1"), &h), ip("203.0.113.9"));
        assert_eq!(visitor(ip("::1"), &h), ip("203.0.113.9"));
        assert_eq!(visitor(ip("192.168.4.20"), &h), ip("192.168.4.20"));
        let bad = with(&[("cf-connecting-ip", "nonsense")]);
        assert_eq!(visitor(ip("127.0.0.1"), &bad), ip("127.0.0.1"));
    }
    #[test]
    fn an_ipv6_home_counts_as_one_visitor() {
        let of = |s| visitor(ip(s), &HeaderMap::new());
        assert_eq!(of("2001:db8:1:2::5"), of("2001:db8:1:2:aaaa::7"));
        assert_ne!(of("2001:db8:1:2::5"), of("2001:db8:1:3::5"));
        assert_eq!(of("::ffff:10.0.0.1"), of("10.0.0.1"));
    }
    #[test]
    fn a_player_is_never_limited_even_after_a_stall() {
        let d = Door::new(9, 9, "");
        let mut p = d.enter(ip("10.0.0.1"), &HeaderMap::new()).ok().unwrap();
        let t = Instant::now();
        // Six stalled seconds arrive at once, then play goes on for a minute.
        assert!((0..204).all(|_| p.message(t) == Verdict::Keep));
        for i in 1..60 * 34 {
            let now = t + Duration::from_millis(i * 1000 / 34);
            assert_eq!(p.message(now), Verdict::Keep);
        }
        // A whole minute at once loses messages, but not the connection.
        let t = t + Duration::from_secs(120);
        assert!((0..2040).all(|_| p.message(t) != Verdict::Close));
        for i in 1..20 * 34 {
            let now = t + Duration::from_millis(i * 1000 / 34);
            assert_eq!(p.message(now), Verdict::Keep);
        }
    }
    #[test]
    fn a_flood_is_skipped_then_cut_off() {
        let d = Door::new(9, 9, "");
        let mut p = d.enter(ip("10.0.0.1"), &HeaderMap::new()).ok().unwrap();
        let t = Instant::now();
        let mut kept = 0;
        for ms in 0..10_000 {
            match p.message(t + Duration::from_millis(ms)) {
                Verdict::Keep => kept += 1,
                Verdict::Skip => {}
                Verdict::Close => {
                    assert!((5_000..6_000).contains(&ms), "closed after {ms} ms");
                    assert!(kept < 1_000, "kept {kept}");
                    return;
                }
            }
        }
        panic!("never closed");
    }
    #[test]
    fn pages_of_other_sites_are_refused() {
        let d = Door::new(9, 9, "https://play.example.com/, http://b.example");
        let ok = |origin: &str, host: &str| d.welcome(&with(&[("origin", origin), ("host", host)]));
        assert!(d.welcome(&with(&[("host", "localhost:8090")])));
        assert!(ok("http://192.168.4.40:8090", "192.168.4.40:8090"));
        assert!(ok("http://localhost:8090", "localhost:8090"));
        assert!(ok(
            "https://Two-Words.trycloudflare.com",
            "two-words.trycloudflare.com"
        ));
        assert!(ok("https://play.example.com", "127.0.0.1:8090"));
        assert!(!ok("https://evil.example", "192.168.4.40:8090"));
        assert!(!ok("http://192.168.4.40:9999", "192.168.4.40:8090"));
        assert!(!ok("null", "192.168.4.40:8090"));
        assert!(!d.welcome(&with(&[("origin", "http://a.example")])));
    }
}
