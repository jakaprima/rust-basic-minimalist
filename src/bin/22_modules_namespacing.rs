// ============================================================
// 22. CODE ORGANIZATION & NAMESPACING (Modules & Crates)
// roadmap: Modules & Crates
// Jalankan: cargo run --bin 22_modules_namespacing
// ============================================================
//
// ISTILAH
// Package : satu project Cargo (punya Cargo.toml). Berisi >= 1 crate.
// Crate   : unit kompilasi. Dua jenis:
//           - binary crate  (punya fn main) -> src/main.rs, src/bin/*.rs
//           - library crate (tanpa main)    -> src/lib.rs (maks 1 per package)
// Module  : namespace di dalam crate (mod), untuk mengelompokkan kode & atur visibility.
// Path    : alamat item -> crate::a::b, super::x, self::y, nama_crate::z
//
// VISIBILITY
// (default)   private: hanya module itu & anak-anaknya
// pub         publik
// pub(crate)  publik hanya di dalam crate ini
// pub(super)  publik hanya untuk module induk
//
// Struktur project ini:
// src/
// ├── lib.rs              <- library crate root: `pub mod matematika; pub mod geometri;`
// ├── matematika.rs       <- module file
// ├── geometri/mod.rs     <- module folder
// ├── geometri/bentuk.rs  <- submodule
// └── bin/*.rs            <- binary crate (materi ini)

// ---------- MEMAKAI LIBRARY CRATE SENDIRI ----------
// nama package "rust-basic-minimalist" -> nama crate "rust_basic_minimalist" (- jadi _)
use rust_basic_minimalist::geometri::bentuk::{self, PersegiPanjang};
use rust_basic_minimalist::geometri::Luas; // trait harus di-import agar method-nya bisa dipanggil
use rust_basic_minimalist::matematika::{self as mtk, is_prima, tambah};
use rust_basic_minimalist::Lingkaran; // hasil re-export (pub use) di lib.rs

// ---------- INLINE MODULE (module di dalam file) ----------
mod restoran {
    // private secara default
    fn masak_rahasia() -> &'static str {
        "bumbu rahasia"
    }

    pub mod depan {
        pub fn terima_tamu() -> String {
            // super = module induk (restoran)
            format!("Selamat datang! (dapur pakai {})", super::masak_rahasia())
        }
    }

    // Struct publik: field tetap private kecuali ditandai pub
    pub struct Sarapan {
        pub roti: String,
        buah: String, // private
    }

    impl Sarapan {
        pub fn musim_panas(roti: &str) -> Sarapan {
            Sarapan {
                roti: roti.to_string(),
                buah: "mangga".to_string(),
            }
        }
        pub fn buah(&self) -> &str {
            &self.buah
        }
    }

    // Enum publik: semua varian otomatis publik
    #[derive(Debug)]
    pub enum Minuman {
        Teh,
        Kopi,
    }
}

// `use` membuat alias pendek. `as` untuk rename.
use restoran::depan::terima_tamu;
use restoran::Minuman as Drink;

fn main() {
    println!("{}", tambah(2, 3));
    println!("{:?}", mtk::bagi(10, 3));
    println!("17 prima? {}", is_prima(17));
    println!("jumlah kuadrat = {}", mtk::jumlah_kuadrat(&[1, 2, 3]));
    // mtk::kuadrat(2); // ERROR: function `kuadrat` is private

    let l = Lingkaran { r: 2.0 };
    let p = PersegiPanjang::new(3.0, 4.0);
    // PersegiPanjang { panjang: 3.0, lebar: 4.0 } // ERROR: field private
    println!("luas lingkaran = {:.2}", l.luas());
    println!("luas persegi panjang = {}", bentuk::format_luas(&p));

    println!("{}", terima_tamu());
    let mut s = restoran::Sarapan::musim_panas("gandum");
    s.roti = String::from("tawar"); // field pub boleh diubah
    println!("roti {} dengan buah {}", s.roti, s.buah());
    println!("{:?} {:?}", Drink::Teh, restoran::Minuman::Kopi);

    // Path absolut ke std
    let now = std::time::Instant::now();
    println!("elapsed: {:?}", now.elapsed());
}
