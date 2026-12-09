// ============================================================
// 01. INTRODUCTION  (roadmap.sh/rust -> Introduction)
// ============================================================
//
// WHAT IS RUST?
// Rust adalah bahasa pemrograman sistem (system programming language) yang
// fokus pada 3 hal: PERFORMANCE, RELIABILITY (memory safety), dan PRODUCTIVITY.
// - Dikompilasi (compiled) langsung ke machine code lewat LLVM -> cepat seperti C/C++.
// - TIDAK pakai Garbage Collector. Memori diatur oleh "Ownership System"
//   yang dicek saat compile oleh "Borrow Checker".
// - Bug seperti null pointer, dangling pointer, data race -> ditolak compiler.
//
// COMPILER vs INTERPRETER (beda dengan Python)
// Python  : source -> interpreter jalankan baris per baris (runtime)
// Rust    : source -> rustc compile -> binary (.exe) -> dijalankan langsung
// Akibatnya: error lebih banyak ketahuan di awal (compile time), program lebih cepat,
// tapi proses compile lebih lama.
//
// WHY USE RUST?
// 1. Memory safe tanpa GC           -> cocok untuk OS, browser, embedded, game engine
// 2. Zero-cost abstraction          -> iterator/generic secepat loop manual
// 3. Fearless concurrency           -> data race ditolak compiler
// 4. Tooling modern                 -> cargo, rustfmt, clippy, rustdoc built-in
// 5. Error message compiler sangat informatif
//
// ENVIRONMENT SETUP
// ------------------------------------------------------------
// Install (Windows):
//   - Download rustup-init.exe dari https://rustup.rs  (atau: winget install Rustlang.Rustup)
//   - Butuh "Visual Studio C++ Build Tools" (MSVC linker), installer rustup akan menawarkan.
// Cek instalasi:
//   rustc --version
//   cargo --version
//   rustup update            # update toolchain
//   rustup component add clippy rustfmt
//
// CARGO = build tool + package manager (mirip pip + venv + setup.py jadi satu)
//   cargo new nama_project   # buat project baru (binary)
//   cargo new --lib nama_lib # buat library
//   cargo build              # compile (debug) -> target/debug/
//   cargo build --release    # compile optimized -> target/release/
//   cargo run                # build + run
//   cargo check              # cek error tanpa menghasilkan binary (cepat)
//   cargo test               # jalankan test
//   cargo fmt                # format kode
//   cargo clippy             # linter, kasih saran kode yang lebih idiomatik
//   cargo doc --open         # generate dokumentasi
//
// IDE & TOOLCHAIN
//   - VS Code + extension "rust-analyzer"  (paling populer)
//   - RustRover (JetBrains)
//   - Toolchain channel: stable, beta, nightly  -> rustup default stable
//
// RUST REPL / PLAYGROUND
//   Rust tidak punya REPL resmi seperti `python`. Gunakan:
//   - https://play.rust-lang.org  (online playground)
//   - `evcxr` (REPL pihak ketiga, juga kernel Jupyter): cargo install evcxr_repl
//
// CARA MENJALANKAN FILE INI:
//   cargo run --bin 01_intro_hello_world
// ============================================================

// `fn main()` adalah entry point program (seperti if __name__ == "__main__")
fn main() {
    // println! adalah MACRO (ditandai tanda seru `!`), bukan function biasa.
    println!("Hello, World!");

    // Format string memakai {} (mirip f-string Python)
    let nama = "Rustacean";
    println!("Halo, {}!", nama);
    println!("Halo, {nama}!"); // inline variable (Rust 2021)

    // Debug print pakai {:?} dan pretty debug pakai {:#?}
    let angka = [1, 2, 3];
    println!("{:?}", angka);

    // print! tanpa newline, eprintln! ke stderr
    print!("tanpa newline... ");
    println!("selesai");
    eprintln!("ini ke stderr");

    // Komentar:
    // ini komentar satu baris
    /* ini komentar
       multi baris */
    // `///` dan `//!` adalah doc comment (untuk dokumentasi, lihat 39_rustdoc.rs)

    // Versi kompilasi tidak bisa dicek runtime seperti sys.version di Python,
    // tapi bisa lihat info lewat env saat compile:
    println!("Package: {} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}
