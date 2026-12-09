// ============================================================
// 08. TRAITS (dasar)
// roadmap: Language Basics -> Constructs -> Traits
// Jalankan: cargo run --bin 08_traits
// ============================================================
// Trait = kumpulan perilaku (method) yang bisa diimplementasikan oleh tipe apa pun.
// Mirip "interface" (Java/Go) atau abstract base class (Python abc.ABC).
// Rust memakai composition lewat trait, BUKAN inheritance.
// Topik lanjutan trait ada di 29_trait_definitions.rs dan 30_trait_bounds_associated_types.rs

use std::fmt;

trait Hewan {
    // method wajib diimplementasi
    fn nama(&self) -> String;
    fn suara(&self) -> String;

    // method dengan default implementation (boleh di-override)
    fn perkenalan(&self) -> String {
        format!("{} berkata {}", self.nama(), self.suara())
    }
}

struct Kucing;
struct Anjing {
    nama: String,
}

impl Hewan for Kucing {
    fn nama(&self) -> String {
        "Kucing".into()
    }
    fn suara(&self) -> String {
        "meong".into()
    }
}

impl Hewan for Anjing {
    fn nama(&self) -> String {
        self.nama.clone()
    }
    fn suara(&self) -> String {
        "guk".into()
    }
    // override default
    fn perkenalan(&self) -> String {
        format!("Anjing bernama {} menggonggong: {}!", self.nama, self.suara())
    }
}

// Menggunakan trait sebagai parameter
// 1) static dispatch (generic, di-compile per tipe -> cepat)
fn kenalkan(h: &impl Hewan) {
    println!("{}", h.perkenalan());
}

// 2) dynamic dispatch (trait object, dyn) -> bisa simpan tipe berbeda di 1 Vec
fn kenalkan_semua(daftar: &[Box<dyn Hewan>]) {
    for h in daftar {
        println!("- {}", h.perkenalan());
    }
}

// Implement trait bawaan std: Display (untuk {}), seperti __str__ di Python
struct Titik {
    x: i32,
    y: i32,
}
impl fmt::Display for Titik {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let k = Kucing;
    let a = Anjing {
        nama: "Bleki".into(),
    };
    kenalkan(&k);
    kenalkan(&a);

    let kebun: Vec<Box<dyn Hewan>> = vec![Box::new(Kucing), Box::new(Anjing { nama: "Doggo".into() })];
    kenalkan_semua(&kebun);

    let t = Titik { x: 3, y: 4 };
    println!("titik = {t}");
    let s = t.to_string(); // to_string() otomatis tersedia jika implement Display
    println!("panjang string = {}", s.len());

    // TRAIT BAWAAN YANG SERING DIPAKAI (cheatsheet):
    // Debug, Display       -> format {:?} / {}
    // Clone, Copy          -> duplikasi nilai
    // PartialEq, Eq        -> ==
    // PartialOrd, Ord      -> < > sort()
    // Hash                 -> bisa jadi key HashMap
    // Default              -> nilai default
    // From / Into          -> konversi tipe
    // Iterator             -> bisa dipakai di for loop
    // Drop                 -> destructor (dipanggil saat keluar scope)
    // Add, Sub, Mul...     -> operator overloading
}
