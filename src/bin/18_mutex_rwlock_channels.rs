// ============================================================
// 18. ADVANCED: Mutex, RwLock, Channels
// roadmap: Language Basics -> Advanced Topics
// Jalankan: cargo run --bin 18_mutex_rwlock_channels
// ============================================================
// Mutex<T>  : hanya 1 thread yang boleh akses (baca/tulis) dalam satu waktu.
// RwLock<T> : banyak pembaca ATAU 1 penulis (cocok data yang lebih sering dibaca).
// Channel   : kirim data antar thread (message passing), "jangan berbagi memori,
//             berbagilah dengan berkomunikasi".
// Biasanya dipakai bersama Arc agar bisa dimiliki banyak thread: Arc<Mutex<T>>.

use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

fn main() {
    // ---------- MUTEX ----------
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut guard = c.lock().unwrap(); // lock -> MutexGuard
                *guard += 1;
            } // guard di-drop -> otomatis unlock (RAII)
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {} (pasti 10000, tanpa race condition)", *counter.lock().unwrap());

    // Bandingkan dengan Python: race condition bisa terjadi kalau lupa Lock.
    // Di Rust, mengubah data bersama TANPA Mutex/atomic = compile error.

    // ---------- RWLOCK ----------
    let cache = Arc::new(RwLock::new(vec![String::from("awal")]));
    let mut hs = vec![];
    for i in 0..3 {
        let c = Arc::clone(&cache);
        hs.push(thread::spawn(move || {
            let baca = c.read().unwrap(); // banyak reader bersamaan OK
            println!("reader {i}: {:?}", *baca);
        }));
    }
    {
        let c = Arc::clone(&cache);
        hs.push(thread::spawn(move || {
            let mut tulis = c.write().unwrap(); // eksklusif
            tulis.push(String::from("ditambah writer"));
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!("cache akhir: {:?}", cache.read().unwrap());

    // ---------- CHANNELS (mpsc = multi producer, single consumer) ----------
    let (tx, rx) = mpsc::channel::<String>();
    for id in 0..3 {
        let tx = tx.clone(); // tiap producer punya sender sendiri
        thread::spawn(move || {
            for j in 0..2 {
                tx.send(format!("worker {id} pesan {j}")).unwrap();
                thread::sleep(Duration::from_millis(10));
            }
        });
    }
    drop(tx); // tutup sender asli, supaya loop rx berhenti saat semua worker selesai
    for pesan in rx {
        // blocking sampai semua sender di-drop
        println!("diterima: {pesan}");
    }

    // sync_channel: channel dengan buffer terbatas (backpressure)
    contoh_sync_channel();

    // try_recv / recv_timeout untuk non-blocking
    let (tx2, rx2) = mpsc::channel::<i32>();
    println!("try_recv kosong: {:?}", rx2.try_recv());
    tx2.send(42).unwrap();
    println!("recv_timeout: {:?}", rx2.recv_timeout(Duration::from_millis(100)));
}

fn contoh_sync_channel() {
    let (tx, rx) = mpsc::sync_channel::<i32>(1); // buffer hanya 1
    let produsen = thread::spawn(move || {
        for i in 1..=3 {
            tx.send(i).unwrap(); // BLOCK kalau buffer penuh, menunggu consumer
        }
    });
    // PENTING: terima dulu, baru join.
    // Kalau join() dipanggil sebelum menerima, produsen macet di send ke-2 -> DEADLOCK.
    for x in rx {
        println!("sync_channel terima {x}");
    }
    produsen.join().unwrap();
}
