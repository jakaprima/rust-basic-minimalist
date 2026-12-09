//! # rust_basic_minimalist (library crate)
//!
//! File `src/lib.rs` adalah ROOT dari LIBRARY CRATE project ini.
//! Semua file di `src/bin/*.rs` adalah BINARY CRATE yang bisa memakai library ini dengan:
//!
//! ```
//! use rust_basic_minimalist::matematika::tambah;
//! assert_eq!(tambah(2, 3), 5);
//! ```
//!
//! Dipakai oleh materi:
//! - `22_modules_namespacing.rs` (code organization)
//! - `24_unit_integration_testing.rs` + folder `tests/` (integration test)
//! - `39_rustdoc.rs` (dokumentasi, `cargo doc --open`)

// `pub mod nama;` -> compiler mencari file `src/nama.rs` atau `src/nama/mod.rs`
pub mod geometri;
pub mod matematika;

// Re-export: supaya user cukup menulis `rust_basic_minimalist::Lingkaran`
pub use geometri::bentuk::Lingkaran;
