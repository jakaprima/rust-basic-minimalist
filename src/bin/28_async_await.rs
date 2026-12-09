// ============================================================
// 28. FUTURES AND ASYNC/AWAIT PARADIGM
// roadmap: Concurrency & Parallelism
// Jalankan: cargo run --bin 28_async_await
// ============================================================
//
// KONSEP
// - `async fn` mengembalikan Future (seperti coroutine di Python asyncio).
// - Future itu LAZY: tidak jalan sampai di-.await atau di-poll oleh EXECUTOR/RUNTIME.
// - Rust std TIDAK menyertakan runtime. Di dunia nyata pakai crate:
//     tokio (paling populer), async-std, smol.
//
// Perbandingan dengan Python:
//   Python : asyncio.run(main())           | await asyncio.sleep(1) | asyncio.gather(a, b)
//   Tokio  : #[tokio::main] async fn main() | tokio::time::sleep(..).await | tokio::join!(a, b)
//
// Contoh dengan tokio (butuh `cargo add tokio --features full`):
//   #[tokio::main]
//   async fn main() {
//       let (a, b) = tokio::join!(ambil("a"), ambil("b"));      // jalan bersamaan
//       let h = tokio::spawn(async { 1 + 1 });                  // task background
//       println!("{a} {b} {}", h.await.unwrap());
//   }
//
// KAPAN async vs thread?
//   async  : I/O-bound, ribuan koneksi (web server, HTTP client, DB)
//   thread : CPU-bound (hitung berat) -> thread / rayon
//
// Supaya file ini bisa jalan TANPA crate, kita buat EXECUTOR MINI sendiri.
// Ini juga membantu memahami cara kerja Future di balik layar.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

// ---------------- EXECUTOR MINI: block_on ----------------
// Menjalankan satu Future sampai selesai. Thread di-park sampai Waker membangunkannya.
struct Bangunkan {
    siap: Mutex<bool>,
    cv: Condvar,
}
impl Wake for Bangunkan {
    fn wake(self: Arc<Self>) {
        *self.siap.lock().unwrap() = true;
        self.cv.notify_one();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = Box::pin(fut);
    let sinyal = Arc::new(Bangunkan { siap: Mutex::new(false), cv: Condvar::new() });
    let waker = Waker::from(Arc::clone(&sinyal));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        // tunggu sampai di-wake
        let mut siap = sinyal.siap.lock().unwrap();
        while !*siap {
            siap = sinyal.cv.wait(siap).unwrap();
        }
        *siap = false;
    }
}

// ---------------- FUTURE MANUAL: Timer ----------------
// Implement trait Future sendiri: poll() -> Pending (belum) / Ready(nilai)
struct Timer {
    selesai: Arc<Mutex<(bool, Option<Waker>)>>,
}
impl Timer {
    fn new(durasi: Duration) -> Self {
        let selesai = Arc::new(Mutex::new((false, None::<Waker>)));
        let s = Arc::clone(&selesai);
        thread::spawn(move || {
            thread::sleep(durasi);
            let mut st = s.lock().unwrap();
            st.0 = true;
            if let Some(w) = st.1.take() {
                w.wake(); // beri tahu executor: poll lagi!
            }
        });
        Timer { selesai }
    }
}
impl Future for Timer {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut st = self.selesai.lock().unwrap();
        if st.0 {
            Poll::Ready(())
        } else {
            st.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

fn sleep(ms: u64) -> Timer {
    Timer::new(Duration::from_millis(ms))
}

// ---------------- JOIN MINI: jalankan 2 future bersamaan ----------------
struct Join2<A: Future, B: Future> {
    a: Pin<Box<A>>,
    b: Pin<Box<B>>,
    hasil_a: Option<A::Output>,
    hasil_b: Option<B::Output>,
}
impl<A: Future, B: Future> Future for Join2<A, B>
where
    A::Output: Unpin,
    B::Output: Unpin,
{
    type Output = (A::Output, B::Output);
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = &mut *self; // aman: semua field Unpin (Pin<Box<..>> & Option<Unpin>)
        if this.hasil_a.is_none() {
            if let Poll::Ready(v) = this.a.as_mut().poll(cx) {
                this.hasil_a = Some(v);
            }
        }
        if this.hasil_b.is_none() {
            if let Poll::Ready(v) = this.b.as_mut().poll(cx) {
                this.hasil_b = Some(v);
            }
        }
        if this.hasil_a.is_some() && this.hasil_b.is_some() {
            Poll::Ready((this.hasil_a.take().unwrap(), this.hasil_b.take().unwrap()))
        } else {
            Poll::Pending
        }
    }
}
fn join<A: Future, B: Future>(a: A, b: B) -> Join2<A, B> {
    Join2 { a: Box::pin(a), b: Box::pin(b), hasil_a: None, hasil_b: None }
}

// ---------------- ASYNC FN ----------------
async fn ambil_data(nama: &str, ms: u64) -> String {
    println!("  mulai ambil {nama}");
    sleep(ms).await; // .await = "tunggu tanpa memblok thread executor"
    println!("  selesai ambil {nama}");
    format!("data-{nama}")
}

async fn program_utama() -> u32 {
    // Berurutan: total ~ 200 + 200 ms
    let t = Instant::now();
    let a = ambil_data("user", 200).await;
    let b = ambil_data("order", 200).await;
    println!("berurutan: {a}, {b} dalam {:?}", t.elapsed());

    // Bersamaan: total ~ 200 ms
    let t = Instant::now();
    let (a, b) = join(ambil_data("produk", 200), ambil_data("stok", 200)).await;
    println!("bersamaan: {a}, {b} dalam {:?}", t.elapsed());

    // async block
    let blok = async {
        sleep(50).await;
        40 + 2
    };
    blok.await
}

fn main() {
    // Future tidak berjalan sampai di-poll:
    let fut = ambil_data("malas", 10);
    println!("future dibuat tapi belum jalan...");
    println!("hasil: {}", block_on(fut));

    let jawaban = block_on(program_utama());
    println!("jawaban = {jawaban}");
}
