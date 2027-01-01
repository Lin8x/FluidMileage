//! `cargo run -p fluidmileage-devserver [port] [web/dist]`: the real core in memory behind http://127.0.0.1.
//! Each page load can use its own empty database by sending a different `db` name.

use fluidmileage_core::App;
use std::{collections::HashMap, io::Read, path::Path};
use tiny_http::{Header, Method, Response, Server};

fn main() {
    let mut a = std::env::args().skip(1);
    let port = a.next().unwrap_or("5174".into());
    let root = a.next().unwrap_or("web/dist".into());
    let srv = Server::http(format!("127.0.0.1:{port}")).expect("port is free");
    println!("http://127.0.0.1:{port}");
    let mut dbs: HashMap<String, App> = HashMap::new();
    for mut r in srv.incoming_requests() {
        let url = r.url().split('?').next().unwrap_or("/").to_string();
        let send = |r: tiny_http::Request, body: Vec<u8>, ty: &str, code: u16| {
            let h = Header::from_bytes("Content-Type", ty).expect("header");
            let _ = r.respond(Response::from_data(body).with_header(h).with_status_code(code));
        };
        if *r.method() == Method::Post {
            let mut t = String::new();
            let _ = r.as_reader().read_to_string(&mut t);
            let v: serde_json::Value = serde_json::from_str(&t).unwrap_or_default();
            let db = dbs.entry(v["db"].as_str().unwrap_or("").into()).or_insert_with(|| App::in_memory().expect("database"));
            send(r, db.call_json(v["cmd"].as_str().unwrap_or(""), &v["args"].to_string()).into_bytes(), "application/json", 200);
            continue;
        }
        let p = if url == "/" || url.contains("..") { "/index.html" } else { &url };
        let ty = match p.rsplit('.').next().unwrap_or("") {
            "html" => "text/html; charset=utf-8",
            "js" => "text/javascript",
            "css" => "text/css",
            "svg" => "image/svg+xml",
            "woff2" => "font/woff2",
            "png" => "image/png",
            _ => "application/octet-stream",
        };
        match std::fs::read(Path::new(&root).join(&p[1..])) {
            Ok(b) => send(r, b, ty, 200),
            Err(_) => send(r, b"not found".to_vec(), "text/plain", 404),
        }
    }
}
