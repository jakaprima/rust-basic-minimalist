//! # 39. DOCUMENTING WITH `rustdoc`
//! roadmap: Documenting with rustdoc
//!
//! Jalankan program : `cargo run --bin 39_rustdoc`
//! Generate docs    : `cargo doc --open`              (dokumentasi library di src/lib.rs)
//! Docs + private   : `cargo doc --document-private-items --open`
//! Jalankan doc test: `cargo test --doc`              (contoh kode di doc library ikut dites)
//!
//! ## Jenis komentar
//! | Sintaks | Fungsi |
//! |---------|--------|
//! | `//`    | komentar biasa (tidak masuk dokumentasi) |
//! | `///`   | doc comment untuk item SETELAHNYA (fn, struct, enum, field, ...) |
//! | `//!`   | doc comment untuk item yang MELINGKUPI (crate / module) — seperti baris ini |
//!
//! Doc comment ditulis dalam **Markdown**: heading, list, tabel, `code`, link, dsb.
//!
//! ## Section yang umum dipakai
//! - `# Examples`  : contoh pemakaian (ikut dites oleh `cargo test --doc` untuk library)
//! - `# Panics`    : kapan function bisa panic
//! - `# Errors`    : kapan mengembalikan `Err`
//! - `# Safety`    : syarat untuk function `unsafe`
//!
//! ## Link antar item (intra-doc links)
//! Tulis nama item di dalam bracket: [`Termometer`], [`Termometer::baca`], [`std::vec::Vec`].
//!
//! Lihat juga contoh doc test yang sungguh dites di `src/matematika.rs` dan `src/lib.rs`.

#![warn(missing_docs)] // beri warning untuk item publik tanpa dokumentasi

use std::fmt;

/// Satuan suhu yang didukung oleh [`Termometer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Satuan {
    /// Derajat Celsius (°C)
    Celsius,
    /// Derajat Fahrenheit (°F)
    Fahrenheit,
}

/// Termometer sederhana yang menyimpan riwayat pembacaan.
///
/// # Examples
///
/// ```ignore
/// let mut t = Termometer::new(Satuan::Celsius);
/// t.catat(25.0);
/// assert_eq!(t.rata_rata(), Some(25.0));
/// ```
/// (`ignore` dipakai karena file `src/bin` tidak ikut doc test; di library, hapus `ignore`.)
#[derive(Debug)]
pub struct Termometer {
    /// Satuan yang dipakai untuk semua pembacaan.
    pub satuan: Satuan,
    riwayat: Vec<f64>,
}

impl Termometer {
    /// Membuat termometer kosong dengan satuan tertentu.
    pub fn new(satuan: Satuan) -> Self {
        Self { satuan, riwayat: Vec::new() }
    }

    /// Mencatat satu pembacaan suhu.
    ///
    /// # Panics
    ///
    /// Panic jika `nilai` adalah `NaN`.
    pub fn catat(&mut self, nilai: f64) {
        assert!(!nilai.is_nan(), "suhu tidak boleh NaN");
        self.riwayat.push(nilai);
    }

    /// Mengambil pembacaan ke-`i`.
    ///
    /// # Errors
    ///
    /// Mengembalikan `Err` berisi pesan jika index di luar jangkauan.
    pub fn baca(&self, i: usize) -> Result<f64, String> {
        self.riwayat.get(i).copied().ok_or_else(|| format!("index {i} tidak ada"))
    }

    /// Rata-rata semua pembacaan, atau `None` jika belum ada data.
    pub fn rata_rata(&self) -> Option<f64> {
        if self.riwayat.is_empty() {
            None
        } else {
            Some(self.riwayat.iter().sum::<f64>() / self.riwayat.len() as f64)
        }
    }
}

impl fmt::Display for Termometer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let simbol = match self.satuan {
            Satuan::Celsius => "°C",
            Satuan::Fahrenheit => "°F",
        };
        write!(f, "{} pembacaan, rata-rata {:.1}{}", self.riwayat.len(), self.rata_rata().unwrap_or(0.0), simbol)
    }
}

/// Entry point contoh.
fn main() {
    let mut t = Termometer::new(Satuan::Celsius);
    t.catat(24.5);
    t.catat(27.0);
    println!("{t}");
    println!("baca(0)={:?} baca(9)={:?}", t.baca(0), t.baca(9));
    println!("Coba: cargo doc --open  (lalu buka modul matematika & geometri)");

    // Atribut dokumentasi lain:
    // #[doc(hidden)]            -> sembunyikan dari docs
    // #[doc(alias = "suhu")]    -> alias pencarian
    // #![doc(html_logo_url = "...")] di lib.rs
    // Tanda ```should_panic, ```no_run, ```compile_fail, ```ignore pada code block doc test
}
