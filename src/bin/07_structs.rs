// ============================================================
// 07. STRUCTS
// roadmap: Language Basics -> Constructs -> Structs
// Jalankan: cargo run --bin 07_structs
// ============================================================
// Struct = kumpulan data bernama (mirip class tanpa inheritance / @dataclass Python).
// Rust TIDAK punya class & inheritance. Perilaku ditambahkan via `impl` dan `trait`.

// #[derive(...)] otomatis membuat implementasi trait umum:
// Debug  -> bisa di-print {:?}       Clone -> .clone()
// PartialEq -> bisa ==              Default -> nilai default
#[derive(Debug, Clone, PartialEq, Default)]
struct User {
    username: String,
    email: String,
    umur: u32,
    aktif: bool,
}

// Tuple struct: field tanpa nama
#[derive(Debug)]
struct Warna(u8, u8, u8);

// Newtype pattern: bungkus tipe agar lebih aman secara tipe
#[derive(Debug, Clone, Copy)]
struct Meter(f64);
#[derive(Debug, Clone, Copy)]
struct Kilogram(f64);

// Unit struct: tanpa field (biasanya untuk marker / implement trait)
#[derive(Debug)]
struct Penanda;

fn buat_user(username: &str, email: &str) -> User {
    User {
        username: username.to_string(),
        email: email.to_string(),
        umur: 0,
        aktif: true,
    }
}

fn main() {
    // Membuat instance
    let mut u1 = User {
        username: String::from("jaka"),
        email: String::from("jaka@contoh.com"),
        umur: 25,
        aktif: true,
    };
    // Akses & ubah field (instance harus `mut`, seluruh struct ikut mutable)
    u1.umur += 1;
    println!("{} umur {}", u1.username, u1.umur);

    // Field init shorthand (di buat_user) + struct update syntax
    let u2 = User {
        email: String::from("budi@contoh.com"),
        username: String::from("budi"),
        ..u1.clone() // sisa field ambil dari u1
    };
    println!("{:?}", u2);
    println!("{:#?}", buat_user("sinta", "sinta@contoh.com")); // pretty print

    // Default
    let kosong = User::default();
    println!("default: {:?}", kosong);
    println!("u1 == u2? {}", u1 == u2);

    // Tuple struct
    let merah = Warna(255, 0, 0);
    println!("merah: {:?} r={}", merah, merah.0);
    let Warna(r, g, b) = merah; // destructuring
    println!("{r} {g} {b}");

    // Newtype: compiler mencegah tertukar antara Meter dan Kilogram
    let tinggi = Meter(1.75);
    let berat = Kilogram(70.0);
    let bmi = berat.0 / (tinggi.0 * tinggi.0);
    println!("BMI = {bmi:.1}");

    let _p = Penanda;
    println!("ukuran unit struct: {} byte", std::mem::size_of::<Penanda>());

    // Method untuk struct -> lihat 09_impl_blocks.rs
}
