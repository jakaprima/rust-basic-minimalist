// ============================================================
// 23. DEPENDENCY MANAGEMENT WITH CARGO & PUBLISHING ON CRATES.IO
// roadmap: Modules & Crates
// Jalankan: cargo run --bin 23_cargo_dependency_publish
// ============================================================
// File ini kebanyakan CATATAN (cheatsheet). Bagian kode menunjukkan info build dari Cargo.
//
// ---------------- Cargo.toml ----------------
// [package]
// name = "nama-app"
// version = "0.1.0"          # Semantic Versioning: MAJOR.MINOR.PATCH
// edition = "2021"           # edisi bahasa: 2015 / 2018 / 2021 / 2024
// description = "..."        # wajib untuk publish
// license = "MIT OR Apache-2.0"  # wajib untuk publish
// repository = "https://github.com/user/repo"
//
// [dependencies]
// serde = "1.0"                                     # ^1.0 -> boleh 1.x terbaru (>=1.0.0, <2.0.0)
// serde_json = "=1.0.100"                           # versi pasti
// tokio = { version = "1", features = ["full"] }    # aktifkan feature
// rand = { version = "0.8", optional = true }       # dependency opsional (via feature)
// util_lokal = { path = "../util" }                 # dependency lokal
// lib_git = { git = "https://github.com/x/y", branch = "main" }
//
// [dev-dependencies]          # hanya untuk test/example/bench
// proptest = "1"
//
// [build-dependencies]        # untuk build.rs
//
// [features]
// default = []
// acak = ["dep:rand"]
//
// [profile.release]
// opt-level = 3
// lto = true
// strip = true
//
// [workspace]                 # monorepo: banyak crate dalam 1 repo
// members = ["app", "core", "utils"]
//
// ---------------- PERINTAH CARGO ----------------
// cargo add serde --features derive   # tambah dependency (edit Cargo.toml otomatis)
// cargo add --dev proptest            # dev-dependency
// cargo remove serde                  # hapus dependency
// cargo update                        # update Cargo.lock ke versi terbaru yang kompatibel
// cargo tree                          # lihat pohon dependency
// cargo build --features acak         # build dengan feature tertentu
// cargo install ripgrep               # install binary dari crates.io
// cargo search json                   # cari crate
// cargo clean                         # hapus folder target/
//
// Cargo.lock: mengunci versi persis semua dependency -> build reproducible.
//   Commit Cargo.lock untuk aplikasi (binary). Untuk library boleh di-commit juga (rekomendasi terbaru).
//
// ---------------- PUBLISH KE CRATES.IO ----------------
// 1. Buat akun di https://crates.io (login via GitHub), ambil API token
// 2. cargo login <token>
// 3. Lengkapi metadata Cargo.toml (description, license, repository, readme, keywords)
// 4. cargo publish --dry-run   # cek dulu
// 5. cargo publish             # upload (versi yang sudah dipublish TIDAK bisa dihapus/ditimpa)
// 6. cargo yank --version 0.1.0        # tarik versi bermasalah (tetap bisa dipakai oleh Cargo.lock lama)
// Dokumentasi otomatis terbit di https://docs.rs
//
// ---------------- CRATE POPULER (lihat juga 38_ecosystem_libraries.rs) ----------------
// serde/serde_json (serialisasi), tokio (async runtime), reqwest (HTTP client),
// clap (CLI args), anyhow/thiserror (error), tracing/log (logging), rand (acak),
// chrono/time (tanggal), regex, rayon (parallel iterator), sqlx/diesel (database), axum (web)

fn main() {
    // Cargo menyediakan environment variable saat compile
    println!("nama package : {}", env!("CARGO_PKG_NAME"));
    println!("versi        : {}", env!("CARGO_PKG_VERSION"));
    println!("deskripsi    : {}", env!("CARGO_PKG_DESCRIPTION"));
    println!("manifest dir : {}", env!("CARGO_MANIFEST_DIR"));

    // cfg! untuk cek konfigurasi compile
    println!("debug build? {}", cfg!(debug_assertions));
    println!("OS windows?  {}", cfg!(target_os = "windows"));

    // Conditional compilation
    #[cfg(target_os = "windows")]
    println!("Halo pengguna Windows!");
    #[cfg(not(target_os = "windows"))]
    println!("Halo pengguna Unix!");
}
