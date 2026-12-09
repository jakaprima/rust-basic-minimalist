// ============================================================
// 02. VARIABLES, DATA TYPES, CONSTANTS
// roadmap: Language Basics -> Syntax and Semantics
// Jalankan: cargo run --bin 02_variables_datatypes_constants
// ============================================================
//
// RINGKASAN TIPE DATA RUST
// Scalar   : i8 i16 i32 i64 i128 isize | u8 u16 u32 u64 u128 usize
//            f32 f64 | bool | char (4 byte, unicode)
// Compound : tuple (i32, f64, char) | array [i32; 5]
// Text     : &str (string slice, immutable) | String (heap, bisa tumbuh)
// Koleksi  : Vec<T>, HashMap<K,V>, HashSet<T>, ... (lihat file 11 & 12)
// "None"   : tidak ada null! pakai Option<T> -> Some(x) / None (lihat file 19)

// CONSTANT: wajib ditulis tipenya, UPPER_SNAKE_CASE, nilai harus diketahui saat compile
const MAX_POINTS: u32 = 100_000; // underscore boleh untuk keterbacaan angka

// STATIC: mirip const, tapi punya alamat memori tetap selama program berjalan
static APP_NAME: &str = "Belajar Rust";

fn main() {
    // ---------- VARIABLE ----------
    // Default variable IMMUTABLE (tidak bisa diubah)
    let x = 5;
    // x = 6; // ERROR: cannot assign twice to immutable variable
    println!("x = {x}");

    // Pakai `mut` agar bisa diubah
    let mut y = 10;
    y += 1;
    println!("y = {y}");

    // ---------- SHADOWING ----------
    // Deklarasi ulang dengan `let` -> variable baru, boleh beda tipe
    let spasi = "   ";
    let spasi = spasi.len(); // dari &str jadi usize
    println!("jumlah spasi = {spasi}");

    // ---------- TYPE ANNOTATION & INFERENCE ----------
    let a: i32 = -42; // signed 32-bit (default integer)
    let b: u8 = 255; // unsigned 8-bit (0..=255)
    let c = 9.75; // default f64
    let d: f32 = 2.5;
    let aktif: bool = true;
    let huruf: char = 'R'; // char pakai kutip satu
    let emoji = '🦀';
    println!("{a} {b} {c} {d} {aktif} {huruf} {emoji}");

    // Literal angka
    let desimal = 98_222;
    let hex = 0xff;
    let oktal = 0o77;
    let biner = 0b1111_0000;
    let byte = b'A'; // u8
    println!("{desimal} {hex} {oktal} {biner} {byte}");

    // ---------- CASTING (konversi tipe) ----------
    // Rust TIDAK melakukan konversi otomatis. Pakai `as` atau From/Into/parse.
    let i = 10_i32;
    let f = i as f64 / 3.0;
    println!("10 / 3 = {f:.2}"); // format 2 angka desimal
    let besar: i64 = i.into(); // konversi aman (lossless) via Into
    let teks = "123";
    let angka: i32 = teks.parse().unwrap(); // string -> angka
    let kembali = angka.to_string(); // angka -> String
    println!("{besar} {angka} {kembali}");

    // ---------- OVERFLOW ----------
    // Mode debug: overflow = panic. Kalau mau eksplisit pakai method:
    let v: u8 = 250;
    println!("checked  : {:?}", v.checked_add(10)); // None
    println!("wrapping : {}", v.wrapping_add(10)); // 4
    println!("saturating: {}", v.saturating_add(10)); // 255

    // ---------- TUPLE & ARRAY (singkat) ----------
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (t1, t2, t3) = tup; // destructuring
    println!("tuple: {} {} {} | akses index: {}", t1, t2, t3, tup.0);

    let arr = [1, 2, 3, 4, 5]; // panjang tetap, tipe [i32; 5]
    let nol = [0; 3]; // [0, 0, 0]
    println!("array: {:?} panjang {} | {:?}", arr, arr.len(), nol);

    // ---------- CEK TIPE ----------
    println!("tipe x: {}", std::any::type_name_of_val(&x));
    println!("ukuran i64: {} byte", std::mem::size_of::<i64>());

    // ---------- CONST & STATIC ----------
    println!("{APP_NAME}: max point {MAX_POINTS}");

    // ---------- PENAMAAN (konvensi) ----------
    // variable & function : snake_case
    // struct, enum, trait : PascalCase
    // const & static      : UPPER_SNAKE_CASE
    // Variable diawali `_` -> tidak muncul warning "unused variable"
    let _belum_dipakai = 0;
}
