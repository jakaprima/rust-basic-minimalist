// ============================================================
// 26. THREADS, CHANNELS AND MESSAGE PASSING
// roadmap: Concurrency & Parallelism
// Jalankan: cargo run --bin 26_threads_channels_message_passing
// ============================================================
//
// Thread di Rust = OS thread asli (1:1). TIDAK ada GIL seperti Python,
// jadi thread benar-benar berjalan paralel di banyak core CPU.
//
// "FEARLESS CONCURRENCY": compiler mencegah data race lewat 2 trait otomatis:
//   Send : tipe aman DIPINDAH ke thread lain       (Rc TIDAK Send, Arc Send)
//   Sync : tipe aman DIPINJAM (&T) dari banyak thread (RefCell TIDAK Sync, Mutex Sync)
//
// Dua gaya:
//   1. Shared state   -> Arc<Mutex<T>> (lihat file 18)
//   2. Message passing -> channel (file ini)

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    // ---------- SPAWN & JOIN ----------
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("  [thread] langkah {i}");
            thread::sleep(Duration::from_millis(20));
        }
        "hasil dari thread" // nilai kembalian thread
    });
    for i in 1..=2 {
        println!("[main] langkah {i}");
        thread::sleep(Duration::from_millis(15));
    }
    let hasil = handle.join().unwrap(); // tunggu thread selesai
    println!("join -> {hasil}");

    // ---------- MOVE CLOSURE ----------
    // Thread bisa hidup lebih lama dari scope, jadi harus memiliki (own) datanya: `move`
    let data = vec![1, 2, 3];
    let h = thread::spawn(move || {
        let total: i32 = data.iter().sum();
        total
    });
    // println!("{:?}", data); // ERROR: data sudah di-move ke thread
    println!("total dari thread = {}", h.join().unwrap());

    // ---------- SCOPED THREAD (Rust 1.63+) ----------
    // Boleh meminjam data lokal tanpa move/Arc, karena semua thread dijamin selesai di akhir scope
    let mut angka = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let (kiri, kanan) = angka.split_at_mut(4);
    thread::scope(|s| {
        s.spawn(|| kiri.iter_mut().for_each(|x| *x *= 10));
        s.spawn(|| kanan.iter_mut().for_each(|x| *x *= 100));
    });
    println!("scoped thread hasil: {:?}", angka);

    // ---------- PARALLEL SUM (CPU-bound) ----------
    let n: u64 = 20_000_000;
    let mulai = Instant::now();
    let serial: u64 = (1..=n).sum();
    let t_serial = mulai.elapsed();

    let jumlah_thread = thread::available_parallelism().map(|x| x.get()).unwrap_or(4) as u64;
    let mulai = Instant::now();
    let potongan = n / jumlah_thread;
    let handles: Vec<_> = (0..jumlah_thread)
        .map(|i| {
            let awal = i * potongan + 1;
            let akhir = if i == jumlah_thread - 1 { n } else { (i + 1) * potongan };
            thread::spawn(move || (awal..=akhir).sum::<u64>())
        })
        .collect();
    let paralel: u64 = handles.into_iter().map(|h| h.join().unwrap()).sum();
    let t_paralel = mulai.elapsed();
    println!("serial={serial} ({t_serial:?}) | paralel={paralel} ({t_paralel:?}) dengan {jumlah_thread} thread");
    // Catatan: compile dengan --release untuk perbandingan yang adil.

    // ---------- MESSAGE PASSING: pipeline producer -> worker -> consumer ----------
    let (tx_tugas, rx_tugas) = mpsc::channel::<u32>();
    let (tx_hasil, rx_hasil) = mpsc::channel::<(u32, u32)>();

    let worker = thread::spawn(move || {
        for x in rx_tugas {
            // loop berhenti ketika semua sender tugas di-drop
            tx_hasil.send((x, x * x)).unwrap();
        }
    });

    let producer = thread::spawn(move || {
        for x in 1..=5 {
            tx_tugas.send(x).unwrap();
        }
        // tx_tugas di-drop di sini
    });

    producer.join().unwrap();
    worker.join().unwrap();
    for (x, kuadrat) in rx_hasil {
        println!("{x}^2 = {kuadrat}");
    }

    // ---------- THREAD BUILDER (nama & ukuran stack) ----------
    let h = thread::Builder::new()
        .name("pekerja-khusus".into())
        .stack_size(4 * 1024 * 1024)
        .spawn(|| format!("saya thread '{}'", thread::current().name().unwrap_or("?")))
        .unwrap();
    println!("{}", h.join().unwrap());

    // ---------- PANIC DI THREAD ----------
    let h = thread::spawn(|| {
        panic!("thread crash");
    });
    println!("thread panic tertangkap via join: {}", h.join().is_err());
}
