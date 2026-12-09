// ============================================================
// 40. DEBUGGING, PERFORMANCE AND PROFILING
// roadmap: Debugging (rust-gdb, rust-lldb) & Performance and Profiling (Criterion.rs)
// Jalankan: cargo run --bin 40_debugging_profiling
//           cargo run --release --bin 40_debugging_profiling   (bandingkan kecepatannya!)
// ============================================================
//
// ---------------- DEBUGGING ----------------
// 1. println! / eprintln! / dbg!   -> cara tercepat
// 2. {:?} dan {:#?}                -> butuh #[derive(Debug)]
// 3. RUST_BACKTRACE=1 cargo run    -> stack trace saat panic
//      PowerShell: $env:RUST_BACKTRACE=1; cargo run --bin 40_debugging_profiling
// 4. Debugger:
//      - VS Code + extension "CodeLLDB" (paling mudah: klik breakpoint, F5)
//      - rust-gdb target/debug/nama   (Linux)   | rust-lldb target/debug/nama (macOS)
//      - Windows MSVC: debugger Visual Studio / WinDbg / CodeLLDB
//    Perintah gdb/lldb dasar: break main.rs:10, run, next, step, print x, bt, continue
// 5. cargo clippy                  -> menemukan bug & kode tidak idiomatik
// 6. cargo miri test (nightly)     -> deteksi undefined behavior pada kode unsafe
// 7. Logging: crate `log` + `env_logger` atau `tracing` (RUST_LOG=debug cargo run)
//
// ---------------- PERFORMANCE ----------------
// - Selalu ukur dengan `--release` (debug build bisa 10-100x lebih lambat)
// - Hindari clone() & alokasi berlebihan, pakai &str / &[T] untuk parameter
// - Vec::with_capacity bila ukuran diketahui
// - Iterator biasanya secepat (atau lebih cepat dari) loop manual -> zero-cost abstraction
// - [profile.release] lto = true, codegen-units = 1 untuk optimasi lebih
//
// ---------------- PROFILING & BENCHMARK ----------------
// - Criterion.rs: benchmark statistik
//     cargo add --dev criterion ; buat benches/bench_saya.rs:
//       use criterion::{criterion_group, criterion_main, Criterion};
//       fn bench(c: &mut Criterion) { c.bench_function("fib 20", |b| b.iter(|| fib(20))); }
//       criterion_group!(benches, bench); criterion_main!(benches);
//     Cargo.toml: [[bench]] name = "bench_saya" harness = false
//     cargo bench
// - cargo flamegraph (cargo install flamegraph) -> grafik fungsi yang paling makan waktu
// - perf (Linux), Instruments (macOS), Visual Studio Profiler / Superluminal (Windows)
// - std::hint::black_box -> cegah compiler meng-optimasi-hapus kode yang di-benchmark

use std::hint::black_box;
use std::time::{Duration, Instant};

#[derive(Debug)]
#[allow(dead_code)]
struct Pesanan {
    id: u32,
    item: Vec<&'static str>,
    total: f64,
}

fn fib_rekursif(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        fib_rekursif(n - 1) + fib_rekursif(n - 2)
    }
}

fn fib_iteratif(n: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

// Mini benchmark: ulangi beberapa kali, ambil rata-rata & minimum
fn ukur<F: FnMut() -> R, R>(nama: &str, iterasi: u32, mut f: F) {
    let mut minimum = Duration::MAX;
    let mulai_total = Instant::now();
    for _ in 0..iterasi {
        let t = Instant::now();
        black_box(f());
        minimum = minimum.min(t.elapsed());
    }
    let rata = mulai_total.elapsed() / iterasi;
    println!("{nama:<28} rata={rata:>10.2?} min={minimum:>10.2?}");
}

fn main() {
    // --- dbg! ---
    let p = Pesanan { id: 1, item: vec!["kopi", "roti"], total: 23_000.0 };
    let total_pajak = dbg!(p.total * 1.11); // print ke stderr: [src/bin/40...rs:NN] p.total * 1.11 = ...
    println!("total pajak = {total_pajak:.0}");
    println!("{:#?}", p);

    // debug_assert! hanya aktif di debug build (hilang di --release)
    debug_assert!(p.total > 0.0, "total harus positif");
    println!("mode: {}", if cfg!(debug_assertions) { "DEBUG" } else { "RELEASE" });

    // --- benchmark sederhana ---
    ukur("fib_rekursif(25)", 10, || fib_rekursif(black_box(25)));
    ukur("fib_iteratif(25)", 10, || fib_iteratif(black_box(25)));

    let data: Vec<u64> = (0..1_000_000).collect();
    ukur("sum loop manual", 10, || {
        let mut s = 0u64;
        for i in 0..data.len() {
            s += data[i];
        }
        s
    });
    ukur("sum iterator", 10, || data.iter().sum::<u64>());

    ukur("Vec push tanpa capacity", 10, || {
        let mut v = Vec::new();
        for i in 0..100_000 {
            v.push(i);
        }
        v
    });
    ukur("Vec push with_capacity", 10, || {
        let mut v = Vec::with_capacity(100_000);
        for i in 0..100_000 {
            v.push(i);
        }
        v
    });
    ukur("String clone berulang", 10, || {
        let s = String::from("rust ").repeat(1000);
        (0..100).map(|_| s.clone().len()).sum::<usize>()
    });
    ukur("String pinjam (&str)", 10, || {
        let s = String::from("rust ").repeat(1000);
        (0..100).map(|_| s.as_str().len()).sum::<usize>()
    });
}
