//! Module `geometri`: contoh module berbentuk FOLDER.
//!
//! Struktur:
//! ```text
//! src/geometri/
//! ├── mod.rs      <- isi module `geometri` (file ini)
//! └── bentuk.rs   <- submodule `geometri::bentuk`
//! ```
//! (Alternatif modern: `src/geometri.rs` + `src/geometri/bentuk.rs`, tanpa mod.rs)

pub mod bentuk;

/// Trait umum untuk bangun datar.
pub trait Luas {
    fn luas(&self) -> f64;
}
