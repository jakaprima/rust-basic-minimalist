// ============================================================
// 24. UNIT & INTEGRATION TESTING
// roadmap: Testing
// Jalankan program : cargo run --bin 24_unit_integration_testing
// Jalankan test    : cargo test --bin 24_unit_integration_testing
// Semua test       : cargo test
// ============================================================
//
// JENIS TEST DI RUST (built-in, tanpa library tambahan seperti pytest/unittest)
// 1. Unit test        : di file yang sama, dalam `#[cfg(test)] mod tests` -> bisa tes fungsi private
//                       (contoh juga ada di src/matematika.rs)
// 2. Integration test : folder `tests/` di root project, tiap file = crate terpisah,
//                       hanya bisa akses API publik library (lihat tests/integration_test.rs)
// 3. Doc test         : contoh kode di dalam doc comment /// ``` ... ``` ikut dijalankan
//
// PERINTAH
// cargo test                      # semua test
// cargo test nama_test            # filter berdasarkan nama
// cargo test -- --nocapture       # tampilkan println! di dalam test
// cargo test -- --test-threads=1  # jalankan berurutan
// cargo test -- --ignored         # jalankan test yang di-#[ignore]
// cargo test --lib                # hanya unit test library
// cargo test --test integration_test   # hanya 1 file integration test
// cargo test --doc                # hanya doc test

#[derive(Debug, PartialEq)]
pub struct Keranjang {
    items: Vec<(String, u32, u32)>, // (nama, harga, qty)
}

impl Keranjang {
    pub fn new() -> Self {
        Self { items: vec![] }
    }

    pub fn tambah(&mut self, nama: &str, harga: u32, qty: u32) {
        if qty == 0 {
            panic!("qty tidak boleh nol");
        }
        self.items.push((nama.to_string(), harga, qty));
    }

    pub fn total(&self) -> u32 {
        self.items.iter().map(|(_, h, q)| h * q).sum()
    }

    pub fn total_diskon(&self, persen: u32) -> Result<u32, String> {
        if persen > 100 {
            return Err(format!("diskon {persen}% tidak valid"));
        }
        Ok(self.total() * (100 - persen) / 100)
    }
}

fn main() {
    let mut k = Keranjang::new();
    k.tambah("kopi", 15000, 2);
    k.tambah("roti", 8000, 1);
    println!("total = {}", k.total());
    println!("diskon 10% = {:?}", k.total_diskon(10));
    println!("Jalankan: cargo test --bin 24_unit_integration_testing");
}

#[cfg(test)]
mod tests {
    use super::*;

    // helper / fixture (seperti setUp)
    fn keranjang_isi() -> Keranjang {
        let mut k = Keranjang::new();
        k.tambah("kopi", 15000, 2);
        k.tambah("roti", 8000, 1);
        k
    }

    #[test]
    fn total_benar() {
        let k = keranjang_isi();
        assert_eq!(k.total(), 38000);
    }

    #[test]
    fn keranjang_kosong_total_nol() {
        assert_eq!(Keranjang::new().total(), 0);
    }

    #[test]
    fn diskon_valid() {
        let k = keranjang_isi();
        assert_eq!(k.total_diskon(50), Ok(19000));
    }

    #[test]
    fn diskon_tidak_valid() {
        let k = keranjang_isi();
        assert!(k.total_diskon(150).is_err(), "diskon >100% harus error");
    }

    // Test yang mengharapkan panic
    #[test]
    #[should_panic(expected = "qty tidak boleh nol")]
    fn qty_nol_panic() {
        let mut k = Keranjang::new();
        k.tambah("x", 1, 0);
    }

    // Test boleh return Result -> bisa pakai `?`
    #[test]
    fn pakai_result() -> Result<(), String> {
        let k = keranjang_isi();
        let t = k.total_diskon(0)?;
        assert_ne!(t, 0);
        Ok(())
    }

    // Test lambat / butuh resource eksternal -> di-skip default
    #[test]
    #[ignore = "contoh test yang di-skip"]
    fn test_lambat() {
        std::thread::sleep(std::time::Duration::from_secs(5));
    }

    // MACRO ASSERT (cheatsheet):
    // assert!(kondisi)              assert!(kondisi, "pesan {}", x)
    // assert_eq!(kiri, kanan)       assert_ne!(kiri, kanan)
    // debug_assert!(...)            -> hanya aktif di debug build
}
