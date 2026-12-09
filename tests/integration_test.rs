// INTEGRATION TEST (materi 24)
// Tiap file di folder `tests/` di-compile sebagai crate terpisah,
// dan memakai library seperti user eksternal: hanya API `pub` yang bisa diakses.
// Jalankan: cargo test --test integration_test

use rust_basic_minimalist::geometri::bentuk::{format_luas, PersegiPanjang};
use rust_basic_minimalist::geometri::Luas;
use rust_basic_minimalist::matematika;
use rust_basic_minimalist::Lingkaran;

#[test]
fn tambah_dan_bagi() {
    assert_eq!(matematika::tambah(10, -3), 7);
    assert_eq!(matematika::bagi(9, 3), Some(3));
    assert_eq!(matematika::bagi(9, 0), None);
}

#[test]
fn luas_bangun() {
    let p = PersegiPanjang::new(2.0, 5.0);
    assert_eq!(p.luas(), 10.0);
    assert_eq!(format_luas(&p), "10.00 cm²");

    let l = Lingkaran { r: 1.0 };
    assert!((l.luas() - std::f64::consts::PI).abs() < 1e-9);
}

#[test]
fn ukuran_negatif_jadi_nol() {
    assert_eq!(PersegiPanjang::new(-1.0, 5.0).luas(), 0.0);
}
