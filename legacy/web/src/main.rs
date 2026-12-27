#![cfg_attr(not(test), windows_subsystem = "windows")]
mod editor;
mod hid;
mod matrix;
mod protocol;
#[cfg(test)]
mod tests;
use hid::Keyboard;
use protocol::{Profile, Res};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    process::Command,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptGenRandom(h: isize, buf: *mut u8, len: u32, flags: u32) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: isize, text: *const u16, title: *const u16, flags: u32) -> i32;
}

#[derive(Default)]
struct Session {
    snapshot: Option<Profile>,
}
impl Session {
    fn run(&mut self, route: &str, body: &[u8]) -> Res<Vec<u8>> {
        let (cmd, num) = route.split_once('/').ok_or("Unknown command.")?;
        let p = num.parse::<u8>().map_err(|_| "Invalid profile.")?;
        if !(1..=3).contains(&p) {
            return Err("Invalid profile.".into());
        }
        let mut device = Keyboard::open()?;
        let profile = match cmd {
            "init" => protocol::active(&mut device)?,
            "read" => p,
            "activate" => {
                protocol::activate(&mut device, p)?;
                if let Some(previous) = self.snapshot.as_ref().filter(|s| s.p == p) {
                    return Ok(previous.bytes());
                }
                p
            }
            "export" => return Profile::read(&mut device, p)?.export(),
            "import" | "save" => {
                let old = self
                    .snapshot
                    .as_ref()
                    .filter(|s| s.p == p)
                    .ok_or("Read the profile first.")?;
                let new = if cmd == "import" {
                    old.import(body)?
                } else {
                    old.edit(std::str::from_utf8(body).map_err(|_| "Invalid edits.")?)?
                };
                old.write(&mut device, &new)?;
                p
            }
            _ => return Err("Unknown command.".into()),
        };
        let loaded = Profile::read(&mut device, profile)?;
        let result = loaded.bytes();
        self.snapshot = Some(loaded);
        Ok(result)
    }
}

struct Server {
    host: String,
    token: String,
    last: Mutex<Instant>,
    session: Mutex<Session>,
}
fn respond(stream: &mut TcpStream, status: &str, mime: &str, data: &[u8]) -> std::io::Result<()> {
    write!(stream,"HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: {mime}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'; form-action 'none'\r\nContent-Length: {}\r\n\r\n",data.len())?;
    stream.write_all(data)
}
impl Server {
    fn serve(&self, mut stream: TcpStream) -> std::io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        stream.set_write_timeout(Some(Duration::from_secs(3)))?;
        let mut reader = BufReader::new((&mut stream).take(131072));
        let mut request = String::new();
        reader.read_line(&mut request)?;
        let mut parts = request.split_whitespace();
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("");
        let mut size = 0;
        let mut host = false;
        let mut origin = false;
        let mut auth = false;
        for _ in 0..100 {
            let mut header = String::new();
            if reader.read_line(&mut header)? == 0 {
                return Ok(());
            }
            if header == "\r\n" {
                break;
            }
            if let Some((name, v)) = header.split_once(':') {
                match name.to_ascii_lowercase().as_str() {
                    "content-length" => size = v.trim().parse::<usize>().unwrap_or(usize::MAX),
                    "host" => host = v.trim() == self.host,
                    "origin" => origin = v.trim() == format!("http://{}", self.host),
                    "x-delta" => auth = v.trim() == self.token,
                    _ => (),
                }
            }
        }
        if host && method == "GET" {
            let (mime, asset) = match path {
                "/" => ("text/html; charset=utf-8", include_str!("../ui/index.html")),
                "/style.css" => ("text/css", include_str!("../ui/style.css")),
                "/matrix.js" => ("text/javascript", include_str!("../ui/matrix.js")),
                "/app.js" => ("text/javascript", include_str!("../ui/app.js")),
                "/controls.js" => ("text/javascript", include_str!("../ui/controls.js")),
                _ => return respond(&mut stream, "404 Not Found", "text/plain", b""),
            };
            return respond(&mut stream, "200 OK", mime, asset.as_bytes());
        }
        if !host || !origin || !auth || method != "POST" || size > 65536 {
            return respond(&mut stream, "403 Forbidden", "text/plain", b"Forbidden");
        }
        let mut body = vec![0; size];
        reader.read_exact(&mut body)?;
        *self.last.lock().unwrap() = Instant::now();
        if path == "/ping" {
            return respond(&mut stream, "200 OK", "text/plain", b"ok");
        }
        let result = self
            .session
            .lock()
            .unwrap()
            .run(path.trim_start_matches('/'), &body);
        match result {
            Ok(data) => respond(&mut stream, "200 OK", "application/octet-stream", &data),
            Err(e) => respond(
                &mut stream,
                "409 Conflict",
                "text/plain; charset=utf-8",
                e.as_bytes(),
            ),
        }
    }
}
fn launch() -> Res<()> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let host = listener.local_addr().unwrap().to_string();
    let mut secret = [0; 32];
    if unsafe { BCryptGenRandom(0, secret.as_mut_ptr(), 32, 2) } != 0 {
        return Err("Cannot initialize session.".into());
    }
    let token: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    let url = format!("http://{host}/#{token}");
    let server = Arc::new(Server {
        host,
        token,
        last: Mutex::new(Instant::now()),
        session: Mutex::new(Session::default()),
    });
    let mut launched = false;
    for root in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
        let Some(dir) = std::env::var_os(root) else {
            continue;
        };
        for relative in [
            r"Microsoft\Edge\Application\msedge.exe",
            r"Google\Chrome\Application\chrome.exe",
            r"BraveSoftware\Brave-Browser\Application\brave.exe",
        ] {
            let exe = std::path::Path::new(&dir).join(relative);
            if exe.is_file()
                && Command::new(exe)
                    .arg(format!("--app={url}"))
                    .spawn()
                    .is_ok()
            {
                launched = true;
                break;
            }
        }
        if launched {
            break;
        }
    }
    if !launched {
        return Err("Microsoft Edge, Chrome or Brave is required.".into());
    }
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    while server.last.lock().unwrap().elapsed() < Duration::from_secs(150) {
        match listener.accept() {
            Ok((socket, _)) if Arc::strong_count(&server) < 16 => {
                let state = server.clone();
                thread::spawn(move || {
                    let _ = state.serve(socket);
                });
            }
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(12))
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}
fn main() {
    if let Err(e) = launch() {
        let text: Vec<u16> = format!("{e}\0").encode_utf16().collect();
        let title: Vec<u16> = "Dark Project Delta\0".encode_utf16().collect();
        unsafe {
            MessageBoxW(0, text.as_ptr(), title.as_ptr(), 16);
        }
    }
}
