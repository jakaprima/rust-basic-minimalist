// ============================================================
// 27. ATOMIC OPERATIONS & MEMORY BARRIERS
// roadmap: Concurrency & Parallelism
// Jalankan: cargo run --bin 27_atomics_memory_barriers
// ============================================================
//
// ATOMIC = operasi yang tidak bisa "terpotong" oleh thread lain, tanpa lock.
// Lebih ringan dari Mutex untuk data sederhana (counter, flag).
// Tipe: AtomicBool, AtomicI32, AtomicU64, AtomicUsize, AtomicPtr, ...
//
// MEMORY ORDERING (memory barrier) -> mengatur bagaimana CPU/compiler boleh
// mengurutkan ulang operasi memori di sekitar atomic:
//   Relaxed : hanya menjamin atomisitas, tanpa jaminan urutan. Cocok untuk counter statistik.
//   Release : (untuk store) semua tulis SEBELUMNYA terlihat oleh thread yang Acquire nilai ini.
//   Acquire : (untuk load)  semua baca SESUDAHNYA melihat data yang di-Release.
//   AcqRel  : gabungan untuk operasi read-modify-write (fetch_add, compare_exchange).
//   SeqCst  : paling ketat, satu urutan global untuk semua thread. Paling aman, sedikit lebih lambat.
// Aturan praktis: kalau ragu pakai SeqCst. Pola umum: Release (penulis) + Acquire (pembaca).

use std::sync::atomic::{fence, AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

static ID_BERIKUTNYA: AtomicUsize = AtomicUsize::new(1); // atomic bisa jadi static (tanpa Mutex)

fn id_baru() -> usize {
    ID_BERIKUTNYA.fetch_add(1, Ordering::Relaxed)
}

fn main() {
    // ---------- COUNTER ATOMIC ----------
    let counter = Arc::new(AtomicU64::new(0));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let c = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..10_000 {
                    c.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", counter.load(Ordering::Relaxed)); // 80000

    // ---------- ID GENERATOR GLOBAL ----------
    let ids: Vec<usize> = (0..3).map(|_| id_baru()).collect();
    println!("id: {:?}", ids);

    // ---------- FLAG STOP (AtomicBool) ----------
    let berjalan = Arc::new(AtomicBool::new(true));
    let b = Arc::clone(&berjalan);
    let worker = thread::spawn(move || {
        let mut putaran = 0u64;
        while b.load(Ordering::Acquire) {
            putaran += 1;
            thread::sleep(Duration::from_millis(1));
        }
        putaran
    });
    thread::sleep(Duration::from_millis(30));
    berjalan.store(false, Ordering::Release);
    println!("worker berhenti setelah {} putaran", worker.join().unwrap());

    // ---------- RELEASE / ACQUIRE: publikasi data ----------
    // Penulis menulis DATA lalu set SIAP (Release). Pembaca menunggu SIAP (Acquire),
    // maka DATA dijamin sudah terlihat.
    let data = Arc::new(AtomicU64::new(0));
    let siap = Arc::new(AtomicBool::new(false));
    let (d, s) = (Arc::clone(&data), Arc::clone(&siap));
    let penulis = thread::spawn(move || {
        d.store(42, Ordering::Relaxed);
        s.store(true, Ordering::Release); // barrier: tulis di atas tidak boleh pindah ke bawah
    });
    while !siap.load(Ordering::Acquire) {
        std::hint::spin_loop();
    }
    println!("data terbaca = {}", data.load(Ordering::Relaxed)); // pasti 42
    penulis.join().unwrap();

    // ---------- COMPARE AND SWAP (CAS) ----------
    let nilai = AtomicU64::new(10);
    let r1 = nilai.compare_exchange(10, 20, Ordering::AcqRel, Ordering::Acquire);
    let r2 = nilai.compare_exchange(10, 30, Ordering::AcqRel, Ordering::Acquire);
    println!("CAS1={:?} CAS2={:?} sekarang={}", r1, r2, nilai.load(Ordering::SeqCst));

    // fetch_update: loop CAS otomatis (misal: kali 2 tapi maksimal 100)
    let _ = nilai.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| Some((v * 2).min(100)));
    println!("setelah fetch_update = {}", nilai.load(Ordering::SeqCst));

    // Method lain: swap, fetch_sub, fetch_max, fetch_min, fetch_and, fetch_or

    // ---------- FENCE (memory barrier eksplisit) ----------
    // Jarang dipakai langsung; biasanya cukup ordering pada operasi atomic.
    fence(Ordering::SeqCst);
    println!("fence dipasang");
}
