//! The phone remote: a small web page haze serves on the home network, for
//! changing channels, pausing and the volume from a phone. Only computers on the
//! local network get an answer, and only with the key in the link (shown, with a QR
//! code, in Settings), so the others on the Wi-Fi can't take over.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The port tried first; the next few are tried after it.
pub const PORT: u16 = 8732;
/// A request bigger than this is turned away.
const MOST: usize = 16 * 1024;

const PAGE: &str = include_str!("phone.html");

/// What the phone asked for.
#[derive(Debug, PartialEq)]
pub enum Command {
    TogglePause,
    /// Next (1) or previous (-1) channel.
    Step(i32),
    Volume(f32),
    ToggleMute,
    GoLive,
    Seek(f64),
    /// Play the channel with this key.
    Play(String),
}

/// What the page shows; haze keeps it up to date.
#[derive(Default)]
pub struct Shown {
    /// What plays: name, programme, paused, volume and so on.
    pub now: Value,
    /// The channels to pick from, and a number that changes when they do.
    pub channels: Arc<Value>,
    pub channels_revision: u64,
}

pub struct Phone {
    pub port: u16,
    pub shown: Arc<Mutex<Shown>>,
    commands: Receiver<Command>,
    stop: Arc<AtomicBool>,
}

impl Phone {
    /// Serve the page to whoever has `key`; `wake` is called when a command comes.
    pub fn start(key: String, wake: impl Fn() + Send + Sync + 'static) -> Result<Phone, String> {
        let listener = (PORT..PORT + 10)
            .find_map(|port| TcpListener::bind(("0.0.0.0", port)).ok())
            .ok_or_else(|| format!("ports {PORT}–{} are all taken", PORT + 9))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let shown = Arc::new(Mutex::new(Shown::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, commands) = channel();
        let server = Server { key, shown: shown.clone(), commands: tx, wake: Arc::new(wake) };
        let stopped = stop.clone();
        std::thread::Builder::new()
            .name("phone".into())
            .spawn(move || {
                while !stopped.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, peer)) if local(peer.ip()) => {
                            let server = server.clone();
                            std::thread::spawn(move || server.answer(stream));
                        }
                        Ok(_) => {}
                        Err(_) => std::thread::sleep(Duration::from_millis(100)),
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        log_info!("phone remote on port {port}");
        Ok(Phone { port, shown, commands, stop })
    }

    /// What the phone asked for since the last look.
    pub fn commands(&self) -> Vec<Command> {
        self.commands.try_iter().collect()
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[derive(Clone)]
struct Server {
    key: String,
    shown: Arc<Mutex<Shown>>,
    commands: Sender<Command>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl Server {
    fn answer(&self, mut stream: TcpStream) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_nonblocking(false);
        let Some((method, path)) = read_request(&stream) else { return };
        let (status, kind, body) = self.respond(&method, &path);
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body));
    }

    fn respond(&self, method: &str, path: &str) -> (&'static str, &'static str, Vec<u8>) {
        let (route, query) = path.split_once('?').unwrap_or((path, ""));
        let params = parse_query(query);
        let param = |k: &str| params.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        if !same(param("k").unwrap_or_default(), &self.key) {
            return (
                "403 Forbidden",
                "text/plain",
                b"This link has no key, or an old one: scan the code in haze's settings again.".to_vec(),
            );
        }
        let json_reply = |v: &Value| ("200 OK", "application/json", v.to_string().into_bytes());
        match (method, route) {
            ("GET", "/") => ("200 OK", "text/html; charset=utf-8", PAGE.as_bytes().to_vec()),
            ("GET", "/api/now") => {
                let shown = self.shown.lock().map(|s| (s.now.clone(), s.channels_revision));
                let (now, revision) = shown.unwrap_or_default();
                json_reply(&json!({"now": now, "channels": revision}))
            }
            ("GET", "/api/channels") => {
                let channels = self.shown.lock().map(|s| s.channels.clone()).unwrap_or_default();
                json_reply(&channels)
            }
            ("POST", "/api/do") => match command(param("a").unwrap_or_default(), param("v")) {
                Some(c) => {
                    let _ = self.commands.send(c);
                    (self.wake)();
                    json_reply(&json!({"ok": true}))
                }
                None => ("400 Bad Request", "text/plain", b"unknown command".to_vec()),
            },
            _ => ("404 Not Found", "text/plain", b"not here".to_vec()),
        }
    }
}

/// The method and path of the request on `stream`; its headers are read and let be.
fn read_request(stream: &TcpStream) -> Option<(String, String)> {
    let mut reader = BufReader::new(stream.take(MOST as u64));
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next()?.to_string(), parts.next()?.to_string());
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).ok()? == 0 || header.trim().is_empty() {
            break;
        }
    }
    Some((method, path))
}

/// The command `action` (with `value`) names.
fn command(action: &str, value: Option<&str>) -> Option<Command> {
    let number = || value.and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite());
    Some(match action {
        "pause" => Command::TogglePause,
        "next" => Command::Step(1),
        "prev" => Command::Step(-1),
        "mute" => Command::ToggleMute,
        "live" => Command::GoLive,
        "volume" => Command::Volume(number()?.clamp(0.0, 1.0) as f32),
        "seek" => Command::Seek(number()?.clamp(-3600.0, 3600.0)),
        "play" => Command::Play(value.filter(|v| !v.is_empty())?.to_string()),
        _ => return None,
    })
}

/// Only the home network: private, link-local and this computer's own addresses.
fn local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return local(IpAddr::V4(v4));
            }
            let first = v6.segments()[0];
            v6.is_loopback() || first & 0xffc0 == 0xfe80 || first & 0xfe00 == 0xfc00
        }
    }
}

/// `a == b`, taking as long whatever they are (so the key can't be guessed by timing).
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

/// `a=1&b=x%20y` as pairs, decoded.
fn parse_query(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode(k), decode(v))
        })
        .collect()
}

fn decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => match u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"), 16) {
                Ok(b) => {
                    out.push(b);
                    i += 2;
                }
                Err(_) => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A new key for the link: 128 random bits, in hex.
pub fn new_key() -> String {
    (0..4).map(|_| format!("{:08x}", fastrand::u32(..))).collect()
}

/// This computer's address on the home network, for the link (IPv4 if it has one).
pub fn address() -> Option<IpAddr> {
    let ips: Vec<IpAddr> =
        if_addrs::get_if_addrs().ok()?.into_iter().map(|i| i.ip()).filter(|ip| !ip.is_loopback() && local(*ip)).collect();
    ips.iter().find(|ip| ip.is_ipv4()).or(ips.first()).copied()
}

/// The link to open on the phone.
pub fn link(ip: IpAddr, port: u16, key: &str) -> String {
    match ip {
        IpAddr::V4(v4) => format!("http://{v4}:{port}/?k={key}"),
        IpAddr::V6(v6) => format!("http://[{v6}]:{port}/?k={key}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> (Server, Receiver<Command>) {
        let (tx, rx) = channel();
        (Server { key: "secret".into(), shown: Arc::default(), commands: tx, wake: Arc::new(|| {}) }, rx)
    }

    #[test]
    fn answers_only_with_the_key() {
        let (s, rx) = server();
        assert_eq!(s.respond("GET", "/").0, "403 Forbidden");
        assert_eq!(s.respond("GET", "/?k=wrong").0, "403 Forbidden");
        assert_eq!(s.respond("POST", "/api/do?a=next&k=secre").0, "403 Forbidden");
        assert!(rx.try_recv().is_err());
        let (status, kind, body) = s.respond("GET", "/?k=secret");
        assert_eq!((status, kind), ("200 OK", "text/html; charset=utf-8"));
        assert!(String::from_utf8(body).unwrap().contains("<title>haze</title>"));
    }

    #[test]
    fn passes_on_what_the_phone_asks() {
        let (s, rx) = server();
        for path in ["/api/do?k=secret&a=next", "/api/do?k=secret&a=volume&v=0.4", "/api/do?k=secret&a=play&v=http%3A%2F%2Fx%2Fch%201"] {
            assert_eq!(s.respond("POST", path).0, "200 OK", "{path}");
        }
        let got: Vec<Command> = rx.try_iter().collect();
        assert_eq!(got, [Command::Step(1), Command::Volume(0.4), Command::Play("http://x/ch 1".into())]);
        assert_eq!(s.respond("POST", "/api/do?k=secret&a=format").0, "400 Bad Request");
        assert_eq!(s.respond("POST", "/api/do?k=secret&a=volume&v=NaN").0, "400 Bad Request");
        assert_eq!(s.respond("GET", "/api/do?k=secret&a=next").0, "404 Not Found", "commands only by POST");
    }

    #[test]
    fn says_what_plays_and_what_there_is() {
        let (s, _) = server();
        {
            let mut shown = s.shown.lock().unwrap();
            shown.now = json!({"name": "Demo One"});
            shown.channels = Arc::new(json!([{"k": "1", "n": "Demo One"}]));
            shown.channels_revision = 7;
        }
        let now: Value = serde_json::from_slice(&s.respond("GET", "/api/now?k=secret").2).unwrap();
        assert_eq!(now, json!({"now": {"name": "Demo One"}, "channels": 7}));
        let channels: Value = serde_json::from_slice(&s.respond("GET", "/api/channels?k=secret").2).unwrap();
        assert_eq!(channels[0]["n"], "Demo One");
    }

    #[test]
    fn keeps_to_the_home_network() {
        for ip in ["192.168.1.20", "10.0.0.5", "172.16.3.4", "127.0.0.1", "169.254.1.1", "fe80::1", "fd00::5", "::ffff:192.168.1.2"] {
            assert!(local(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "172.32.0.1", "2001:4860::8888", "::ffff:8.8.8.8"] {
            assert!(!local(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn reads_links() {
        assert_eq!(
            parse_query("a=play&v=x%20y+z&k="),
            [("a".into(), "play".into()), ("v".into(), "x y z".into()), ("k".into(), String::new())]
        );
        assert_eq!(decode("100%"), "100%");
        assert_eq!(decode("%zz"), "%zz");
        assert_eq!(new_key().len(), 32);
        assert_eq!(link("192.168.1.2".parse().unwrap(), 8732, "ab"), "http://192.168.1.2:8732/?k=ab");
    }

    #[test]
    fn serves_over_the_network() {
        let phone = Phone::start("k1".into(), || {}).unwrap();
        let mut stream = TcpStream::connect(("127.0.0.1", phone.port)).unwrap();
        stream.write_all(b"POST /api/do?k=k1&a=pause HTTP/1.1\r\nHost: x\r\nContent-Length: 0\r\n\r\n").unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 200 OK"), "{reply}");
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(phone.commands(), [Command::TogglePause]);
    }
}
