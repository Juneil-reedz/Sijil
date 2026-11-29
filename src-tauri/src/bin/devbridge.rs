//! Serves the same `dispatch` over HTTP so the screens can run in a browser during development
//! and in the end-to-end test: POST /api {"cmd": "...", "args": {...}}.
use serde_json::{json, Value};
use sijil_lib::api::{dispatch, AppState, Paths};
use std::io::Read;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".devdata".into());
    let state = AppState::open(Paths::in_dir(std::path::PathBuf::from(&dir))).expect("open database");
    let port = std::env::var("PORT").unwrap_or_else(|_| "8787".into());
    let server = tiny_http::Server::http(format!("127.0.0.1:{port}")).expect("start server");
    eprintln!("Sijil dev bridge on http://127.0.0.1:{port} (data in {dir})");
    for mut req in server.incoming_requests() {
        let mut body = String::new();
        let _ = req.as_reader().read_to_string(&mut body);
        let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
        let cmd = v["cmd"].as_str().unwrap_or("").to_string();
        let out = match dispatch(&state, &cmd, &v["args"]) {
            Ok(r) => json!({ "ok": r }),
            Err(e) => json!({ "err": e }),
        };
        let h = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
        let _ = req.respond(tiny_http::Response::from_string(out.to_string()).with_header(h));
    }
}
