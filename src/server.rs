//! A tiny web server for our own window. It only listens on this computer, and every request that
//! says or does something needs a key that changes at each start: a web page cannot guess it.

use crate::{brain::{self, Brain, Change, Repeat, Understood}, health::Health, json::Json, map, win};
use std::{io::{self, BufRead, BufReader, Read, Write}, net::{Ipv4Addr, TcpListener, TcpStream}, sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex, MutexGuard}, time::Duration};

include!(concat!(env!("OUT_DIR"), "/ui.rs"));

const LIMIT: u64 = 64 * 1024;
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

type Answer = Result<Json, String>;

pub struct Server {
    port: u16,
    key: String,
    brain: Arc<Mutex<Brain>>,
    health: Health,
    /// The last page asked from the desktop, and how many times one was asked.
    asked: Mutex<(u32, String)>,
    /// How many windows are listening.
    windows: AtomicUsize,
}

struct Request {
    method: String,
    path: String,
    host: String,
    origin: Option<String>,
    key: String,
    body: String,
}

impl Server {
    pub fn start(brain: Arc<Mutex<Brain>>, health: Health) -> io::Result<Arc<Self>> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let key = win::random::<24>()?.iter().map(|byte| format!("{byte:02x}")).collect();
        let server = Arc::new(Self { port: listener.local_addr()?.port(), key, brain, health, asked: Mutex::default(), windows: AtomicUsize::new(0) });
        let serving = server.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let server = serving.clone();
                std::thread::spawn(move || { let _ = server.serve(stream); });
            }
        });
        Ok(server)
    }

    /// The key travels after the #, a part of the address that browsers never send anywhere.
    pub fn address(&self, page: &str) -> String { format!("http://127.0.0.1:{}/#cle={}/{page}", self.port, self.key) }

    /// Brings the window in front, on this page. A window that is already open turns to it by itself.
    pub fn show(&self, page: &str) {
        let mut asked = self.asked();
        *asked = (asked.0 + 1, page.into());
        drop(asked);
        win::show(&self.address(page));
    }

    fn asked(&self) -> MutexGuard<'_, (u32, String)> { self.asked.lock().unwrap_or_else(|broken| broken.into_inner()) }

    fn brain(&self) -> MutexGuard<'_, Brain> { self.brain.lock().unwrap_or_else(|broken| broken.into_inner()) }

    fn serve(&self, stream: TcpStream) -> io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let _ = stream.set_nodelay(true);
        let mut out = stream.try_clone()?;
        let Some(request) = read(stream)? else { return send(&mut out, 400, "text/plain", b"") };
        // A hostile site can point its own name at 127.0.0.1. It cannot change these two headers.
        let own = format!("127.0.0.1:{}", self.port);
        if request.host != own || request.origin.as_ref().is_some_and(|origin| *origin != format!("http://{own}")) { return send(&mut out, 403, "text/plain", b""); }
        let Some(path) = request.path.strip_prefix("/api/") else {
            let name = if request.path == "/" { "index.html" } else { &request.path[1..] };
            return match FILES.iter().find(|(path, _, _)| *path == name) {
                Some((_, kind, data)) if request.method == "GET" => send(&mut out, 200, kind, data),
                _ => send(&mut out, 404, "text/plain", b""),
            };
        };
        if !same(&request.key, &self.key) { return send(&mut out, 401, "application/json", br#"{"error":"Cette fenetre est perimee"}"#); }
        let answer = match (request.method.as_str(), path) {
            ("GET", "stream") => {
                self.windows.fetch_add(1, Ordering::Relaxed);
                let end = self.stream(out);
                // Nobody is imagining any more: the panda feels the truth again.
                if self.windows.fetch_sub(1, Ordering::Relaxed) == 1 { self.health.pretend(vec![]); }
                return end;
            }
            ("GET", "state") => Ok(self.state()),
            ("POST", path) => self.act(path, &Json::parse(&request.body).unwrap_or_default()),
            _ => Err("Adresse inconnue".into()),
        };
        match answer {
            Ok(json) => send(&mut out, 200, "application/json", json.to_string().as_bytes()),
            Err(error) => send(&mut out, 409, "application/json", map! { "error": error }.to_string().as_bytes()),
        }
    }

    fn state(&self) -> Json {
        let tasks: Vec<Json> = self.brain().tasks.iter().map(brain::Task::json).collect();
        let (times, page) = self.asked().clone();
        map! { "now": win::clock(), "tasks": tasks, "health": self.health.json(), "asked": map! { "times": times as f64, "page": page } }
    }

    fn act(&self, path: &str, body: &Json) -> Answer {
        let now = win::clock();
        let sentence = || brain::clean(body.get("sentence").text());
        match path {
            "understand" => {
                let Understood { text, due, repeat } = brain::understand(&sentence(), now);
                Ok(map! { "text": text, "due": due.map(|due| due as f64), "repeat": repeat.name() })
            }
            "remember" => {
                let mut wanted = brain::understand(&sentence(), now);
                // The clock of the window has the last word.
                wanted.due = if let Json::Number(due) = body.get("due") { Some(*due as i64) } else { None };
                wanted.repeat = if wanted.due.is_some() { Repeat::named(body.get("repeat").text()) } else { Repeat::Never };
                Ok(self.brain().add_at(wanted, now)?.json())
            }
            "change" => {
                let change = match body.get("what").text() {
                    "done" => Change::Done,
                    "undo" => Change::Undo,
                    "forget" => Change::Forget,
                    "later" => Change::Later((body.get("minutes").number() as i64).clamp(1, 60 * 24 * 366)),
                    _ => return Err("Je ne comprends pas".into()),
                };
                self.brain().change(body.get("id").number() as u32, change, now).map_err(|error| error.to_string())?;
                Ok(Json::Null)
            }
            "pretend" => {
                let known = self.health.checks();
                let wanted = body.get("list").list().iter().filter(|one| known.iter().any(|check| check.id == one.get("id").text())).map(|one| (one.get("id").text().to_string(), one.get("fixed").truth())).collect();
                self.health.pretend(wanted);
                Ok(Json::Null)
            }
            "hush" => {
                self.health.hush(body.get("id").text(), body.get("quiet").truth());
                Ok(Json::Null)
            }
            // Only the pages that the panda knows: the window cannot ask for anything else.
            "open" => {
                let id = body.get("id").text();
                let check = self.health.checks().into_iter().find(|check| check.id == id).ok_or("Je ne connais pas ce réglage")?;
                win::open(check.page);
                Ok(Json::Null)
            }
            _ => Err("Adresse inconnue".into()),
        }
    }

    /// Sends the whole state again each time something changes. It is small, and never out of step.
    fn stream(&self, mut out: TcpStream) -> io::Result<()> {
        write!(out, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n")?;
        let (mut last, mut quiet) = (None, 0);
        loop {
            let now = Some((self.health.version(), self.brain().version, self.asked().0, win::clock()));
            if last != now {
                write!(out, "data: {}\n\n", self.state())?;
                out.flush()?;
                (last, quiet) = (now, 0);
            } else if quiet > 40 {
                // Tells a window that is still open from one that was closed.
                write!(out, ":\n\n")?;
                quiet = 0;
            }
            quiet += 1;
            std::thread::sleep(Duration::from_millis(150));
        }
    }
}

/// Takes the same time whatever the number of right letters.
fn same(given: &str, key: &str) -> bool { given.len() == key.len() && given.bytes().zip(key.bytes()).fold(0, |sum, (a, b)| sum | (a ^ b)) == 0 }

fn read(stream: TcpStream) -> io::Result<Option<Request>> {
    let mut reader = BufReader::new(stream.take(LIMIT));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (Some(method), Some(path)) = (parts.next(), parts.next()) else { return Ok(None) };
    if !path.starts_with('/') { return Ok(None); }
    let mut request = Request { method: method.into(), path: path.split('?').next().unwrap_or("/").into(), host: String::new(), origin: None, key: String::new(), body: String::new() };
    let mut length = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 { return Ok(None); }
        let line = line.trim_end();
        if line.is_empty() { break; }
        let Some((name, value)) = line.split_once(':') else { return Ok(None) };
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "host" => request.host = value.into(),
            "origin" => request.origin = Some(value.into()),
            "x-panda" => request.key = value.into(),
            "content-length" => length = value.parse().unwrap_or(LIMIT + 1),
            _ => {}
        }
    }
    if length > LIMIT / 2 { return Ok(None); }
    let mut body = vec![0; length as usize];
    reader.read_exact(&mut body)?;
    request.body = String::from_utf8(body).unwrap_or_default();
    Ok(Some(request))
}

fn send(out: &mut TcpStream, status: u16, kind: &str, body: &[u8]) -> io::Result<()> {
    let reason = match status { 200 => "OK", 400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden", 404 => "Not Found", _ => "Conflict" };
    write!(out, "HTTP/1.1 {status} {reason}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nContent-Security-Policy: {POLICY}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nConnection: close\r\n\r\n", body.len())?;
    out.write_all(body)?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(server: &Server, head: &str, body: &str) -> String {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, server.port)).unwrap();
        write!(stream, "{head}Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        answer
    }

    #[test]
    fn only_our_window_is_heard() {
        let folder = std::env::temp_dir().join(format!("vulnagotchi-serveur-{}", std::process::id()));
        let brain = Arc::new(Mutex::new(Brain::open(folder.join("cerveau.json"))));
        let server = Server::start(brain.clone(), Health::open(folder.join("vie.json"), win::clock())).unwrap();
        let (host, key) = (format!("Host: 127.0.0.1:{}\r\n", server.port), format!("X-Panda: {}\r\n", server.key));
        let status = |head: &str, body: &str| ask(&server, head, body)[9..12].to_string();
        assert_eq!(status(&format!("GET / HTTP/1.1\r\n{host}"), ""), "200");
        assert_eq!(status(&format!("GET /../Cargo.toml HTTP/1.1\r\n{host}"), ""), "404");
        // Without the key, with another name, or from another site: nothing.
        assert_eq!(status(&format!("GET /api/state HTTP/1.1\r\n{host}"), ""), "401");
        assert_eq!(status(&format!("GET /api/state HTTP/1.1\r\nHost: pirate.example\r\n{key}"), ""), "403");
        assert_eq!(status(&format!("POST /api/remember HTTP/1.1\r\n{host}{key}Origin: http://pirate.example\r\n"), "{}"), "403");
        assert_eq!(status(&format!("POST /api/open HTTP/1.1\r\n{host}{key}"), r#"{"id":"calc.exe"}"#), "409");
        // The time of the clock wins over the one of the sentence.
        let due = win::clock() + 90;
        let answer = ask(&server, &format!("POST /api/remember HTTP/1.1\r\n{host}{key}"), &format!(r#"{{"sentence":"appeler demain à 14h","due":{due},"repeat":""}}"#));
        assert!(answer.contains(r#""text":"Appeler""#), "{answer}");
        assert_eq!(brain.lock().unwrap().tasks[0].due, Some(due));
        assert_eq!(status(&format!("POST /api/change HTTP/1.1\r\n{host}{key}"), r#"{"id":1,"what":"done"}"#), "200");
        assert!(brain.lock().unwrap().tasks[0].done.is_some());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
