// ============================================================
// 15. DEEP DIVE: STACK vs HEAP
// roadmap: Language Basics -> Ownership System
// Jalankan: cargo run --bin 15_stack_vs_heap
// ============================================================
//
// STACK
// - LIFO, sangat cepat (cukup geser stack pointer)
// - Ukuran data HARUS diketahui saat compile (i32, f64, bool, char, [T; N], tuple, struct berisi tipe tsb)
// - Otomatis dibersihkan saat function selesai
// - Terbatas (default thread utama ~1-8 MB) -> rekursi terlalu dalam = stack overflow
//
// HEAP
// - Untuk data yang ukurannya dinamis / tidak diketahui saat compile (String, Vec, HashMap, Box)
// - Alokasi lebih lambat (allocator mencari blok kosong), akses via pointer
// - Di Rust dibebaskan otomatis saat OWNER di-drop (bukan GC)
//
// Contoh layout `let s = String::from("halo");`
//
//      STACK (s)                       HEAP
//   +-----------+------+          +---+---+---+---+
//   | ptr       |  ----+--------> | h | a | l | o |
//   | len       |  4   |          +---+---+---+---+
//   | capacity  |  4   |
//   +-----------+------+
//
// `let s2 = s;` -> hanya 3 field di stack yang disalin, lalu s dianggap invalid (MOVE).
// Kalau keduanya valid, saat drop memori heap akan di-free 2x (double free) -> makanya Rust pakai move.

use std::mem::size_of;

#[allow(dead_code)]
struct Titik {
    x: f64,
    y: f64,
}

fn main() {
    // Ukuran tipe di STACK
    println!("i32        : {} byte", size_of::<i32>());
    println!("f64        : {} byte", size_of::<f64>());
    println!("char       : {} byte", size_of::<char>());
    println!("[i32; 4]   : {} byte", size_of::<[i32; 4]>());
    println!("Titik      : {} byte", size_of::<Titik>());

    // Tipe "smart pointer": bagian di stack hanya pointer/metadata
    println!("String     : {} byte (ptr+len+cap)", size_of::<String>());
    println!("Vec<i64>   : {} byte (ptr+len+cap)", size_of::<Vec<i64>>());
    println!("Box<[u8;1000]>: {} byte (hanya pointer)", size_of::<Box<[u8; 1000]>>());
    println!("&str       : {} byte (fat pointer: ptr+len)", size_of::<&str>());
    println!("&[i32]     : {} byte (fat pointer)", size_of::<&[i32]>());
    println!("Option<Box<i32>>: {} byte (null pointer optimization!)", size_of::<Option<Box<i32>>>());

    // Capacity vs length pada Vec (heap tumbuh otomatis)
    let mut v: Vec<i32> = Vec::with_capacity(2);
    for i in 0..5 {
        v.push(i);
        println!("len={} capacity={} ptr={:p}", v.len(), v.capacity(), v.as_ptr());
    }
    // Perhatikan ptr berubah saat capacity berubah -> realokasi heap.
    // Inilah sebabnya borrow checker melarang memegang &v[0] sambil v.push().

    // Box: memindahkan data ke heap secara eksplisit
    let di_stack = Titik { x: 1.0, y: 2.0 };
    let di_heap: Box<Titik> = Box::new(Titik { x: 3.0, y: 4.0 });
    println!("stack addr={:p} heap addr={:p}", &di_stack, &*di_heap);

    // Alamat variable lokal (stack) vs isi String (heap)
    let s = String::from("halo");
    println!("s (stack) di {:p}, isi (heap) di {:p}", &s, s.as_ptr());

    // KAPAN PAKAI HEAP?
    // - ukuran tidak diketahui saat compile (input user, file, network)
    // - data besar yang ingin di-move murah (move Box = salin 8 byte pointer saja)
    // - tipe rekursif (linked list, tree) -> Box
    // - shared ownership -> Rc / Arc (lihat 17_smart_pointers_box_rc_arc.rs)
}
