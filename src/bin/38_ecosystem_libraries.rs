// ============================================================
// 38. ECOSYSTEM AND LIBRARIES (cheatsheet crate populer)
// roadmap: Web Development, Async, Networking, Serialization, Database, Cryptography,
//          CLI, Game, GUI, Embedded, WebAssembly
// Jalankan: cargo run --bin 38_ecosystem_libraries
// ============================================================
// File ini berisi CATATAN + contoh kode (dalam komentar) karena butuh crate eksternal.
// Untuk mencoba: buat project baru `cargo new coba`, `cargo add <crate>`, salin contohnya.
//
// ======================= WEB DEVELOPMENT =======================
// axum   (rekomendasi roadmap, dari tim tokio) | actix-web | rocket | loco (ala Rails) | leptos (fullstack/WASM)
//   cargo add axum tokio --features tokio/full
//
//   use axum::{routing::get, Router, Json};
//   #[tokio::main]
//   async fn main() {
//       let app = Router::new()
//           .route("/", get(|| async { "Halo axum" }))
//           .route("/json", get(|| async { Json(serde_json::json!({"ok": true})) }));
//       let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
//       axum::serve(listener, app).await.unwrap();
//   }
//
// ======================= ASYNC RUNTIME =======================
// tokio (paling populer) | async-std | smol
//   #[tokio::main]
//   async fn main() {
//       let h = tokio::spawn(async { 1 + 1 });
//       tokio::time::sleep(std::time::Duration::from_millis(100)).await;
//       println!("{}", h.await.unwrap());
//   }
//
// ======================= NETWORKING =======================
// reqwest (HTTP client, seperti `requests` di Python) | hyper (HTTP low-level) | quinn (QUIC)
//   cargo add reqwest --features json ; cargo add tokio --features full
//   let body = reqwest::get("https://httpbin.org/get").await?.text().await?;
//   // blocking (tanpa async): reqwest::blocking::get(url)?.text()?
//
// ======================= SERIALIZATION =======================
// serde (+ serde_json, toml, serde_yaml, csv) | json-rust | toml-rust
//   cargo add serde --features derive ; cargo add serde_json
//   #[derive(Serialize, Deserialize, Debug)]
//   struct User { nama: String, umur: u8 }
//   let u: User = serde_json::from_str(r#"{"nama":"ani","umur":20}"#)?;
//   let s = serde_json::to_string_pretty(&u)?;
//
// ======================= DATABASE & ORM =======================
// sqlx (async, query dicek saat compile) | diesel (ORM, sync) | rusqlite (SQLite) | sea-orm
//   let pool = sqlx::PgPool::connect("postgres://user:pass@localhost/db").await?;
//   let rows: Vec<(i64, String)> = sqlx::query_as("SELECT id, nama FROM users")
//       .fetch_all(&pool).await?;
//
//   // rusqlite
//   let conn = rusqlite::Connection::open("data.db")?;
//   conn.execute("CREATE TABLE IF NOT EXISTS t (id INTEGER PRIMARY KEY, nama TEXT)", [])?;
//
// ======================= CRYPTOGRAPHY =======================
// ring | rustls (TLS) | RustCrypto (sha2, aes-gcm, argon2) | sodiumoxide (deprecated -> pakai dryoc/libsodium-sys)
//   use sha2::{Sha256, Digest};
//   let hash = Sha256::digest(b"halo");  println!("{:x}", hash);
//   // Jangan membuat algoritma kripto sendiri untuk produksi!
//
// ======================= CLI UTILITIES =======================
// clap (argument parser, seperti argparse) | structopt (sudah digabung ke clap v3+) | termion/crossterm (terminal)
// indicatif (progress bar) | dialoguer (prompt interaktif) | colored (warna)
//   use clap::Parser;
//   #[derive(Parser)]
//   struct Args { #[arg(short, long)] nama: String, #[arg(short, long, default_value_t = 1)] jumlah: u8 }
//   let args = Args::parse();
//
// ======================= GAME DEVELOPMENT =======================
// bevy (ECS, paling populer) | macroquad (simple) | ggez | fyrox (editor 3D) | wgpu (grafis low-level)
//
// ======================= GUI =======================
// tauri (UI web + backend Rust, alternatif Electron) | iced (Elm-like) | egui (immediate mode)
// gtk-rs | slint | gpui (dari editor Zed)
//
// ======================= EMBEDDED & SYSTEMS =======================
// embedded-hal (abstraksi hardware) | rppal (Raspberry Pi GPIO) | nrf-hal | esp-hal | embassy (async embedded)
// #![no_std] -> tanpa standard library untuk microcontroller
//
// ======================= WEBASSEMBLY =======================
// wasm-bindgen (interop JS <-> Rust) | wasm-pack (build & publish ke npm) | wasmer / wasmtime (runtime WASM)
//   use wasm_bindgen::prelude::*;
//   #[wasm_bindgen]
//   pub fn tambah(a: i32, b: i32) -> i32 { a + b }
//   // wasm-pack build --target web
//
// ======================= LAINNYA (sering dipakai) =======================
// anyhow / thiserror (error) | tracing / log + env_logger (logging) | rand | chrono / time
// regex | rayon (paralel iterator: .par_iter()) | itertools | once_cell / std::sync::LazyLock
// dotenvy (.env) | uuid | criterion (benchmark, file 40)
//
// Cari crate: https://crates.io  | https://lib.rs  | daftar kurasi: https://blessed.rs

// Bagian kode: padanan beberapa crate di atas memakai std saja
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

// Mini "serde": serialisasi manual ke format key=value
#[derive(Debug, PartialEq)]
struct Config {
    host: String,
    port: u16,
}
impl Config {
    fn serialize(&self) -> String {
        format!("host={}\nport={}", self.host, self.port)
    }
    fn deserialize(s: &str) -> Result<Self, String> {
        let m: HashMap<&str, &str> = s.lines().filter_map(|l| l.split_once('=')).collect();
        Ok(Config {
            host: m.get("host").ok_or("host hilang")?.to_string(),
            port: m.get("port").ok_or("port hilang")?.parse::<u16>().map_err(|e| e.to_string())?,
        })
    }
}

// Mini web server HTTP dengan std::net (yang dilakukan axum/actix, tapi jauh lebih lengkap)
fn tangani(mut stream: TcpStream) {
    let mut baris = String::new();
    {
        let mut reader = BufReader::new(&stream);
        let _ = reader.read_line(&mut baris); // baris pertama: "GET /path HTTP/1.1"
        // Baca sisa header sampai baris kosong. Kalau socket ditutup saat masih ada data
        // yang belum dibaca, Windows mengirim RST dan client bisa mendapat "connection reset".
        loop {
            let mut header = String::new();
            match reader.read_line(&mut header) {
                Ok(0) => break,
                Ok(_) if header == "\r\n" => break,
                Ok(_) => continue,
                Err(_) => break,
            }
        }
    } // reader (yang meminjam stream) selesai di sini
    let path = baris.split_whitespace().nth(1).unwrap_or("/");
    let body = format!("Halo dari server Rust! path={path}");
    let resp = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = stream.write_all(resp.as_bytes());
}

fn main() {
    let c = Config { host: "localhost".into(), port: 8080 };
    let teks = c.serialize();
    println!("serialize:\n{teks}");
    println!("deserialize: {:?}", Config::deserialize(&teks));
    println!("rusak: {:?}", Config::deserialize("host=x\nport=abc"));

    // Server di port acak (0) lalu kita request sendiri sebagai client
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        if let Some(Ok(stream)) = listener.incoming().next() {
            tangani(stream);
        }
    });

    let mut client = TcpStream::connect(addr).unwrap();
    client.write_all(b"GET /belajar HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut respon = String::new();
    std::io::Read::read_to_string(&mut client, &mut respon).unwrap();
    println!("--- respon dari {addr} ---\n{respon}");
    server.join().unwrap();
}
