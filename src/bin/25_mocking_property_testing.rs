// ============================================================
// 25. MOCKING & PROPERTY BASED TESTING
// roadmap: Testing
// Jalankan test: cargo test --bin 25_mocking_property_testing
// ============================================================
//
// MOCKING
// Rust tidak punya monkey-patching seperti unittest.mock di Python.
// Caranya: DEPENDENCY INJECTION lewat TRAIT. Kode produksi bergantung pada trait,
// lalu di test kita berikan implementasi palsu (mock / fake / stub).
// Crate populer: `mockall` (generate mock otomatis dengan #[automock]).
//
// PROPERTY BASED TESTING
// Daripada menulis contoh input satu per satu, kita nyatakan PROPERTI yang harus
// selalu benar, lalu framework men-generate ratusan input acak.
// Crate populer: `proptest`, `quickcheck` (mirip Hypothesis di Python).
// Di sini dibuat versi mini tanpa crate (PRNG sederhana) agar konsepnya terlihat.

// ---------------- MOCKING ----------------
pub trait PengirimEmail {
    fn kirim(&self, ke: &str, pesan: &str) -> Result<(), String>;
}

pub trait Jam {
    fn jam_sekarang(&self) -> u32; // 0..23
}

pub struct Notifikasi<'a, E: PengirimEmail, J: Jam> {
    email: &'a E,
    jam: &'a J,
}

impl<'a, E: PengirimEmail, J: Jam> Notifikasi<'a, E, J> {
    pub fn new(email: &'a E, jam: &'a J) -> Self {
        Self { email, jam }
    }

    pub fn sapa(&self, user: &str) -> Result<String, String> {
        let salam = match self.jam.jam_sekarang() {
            0..=10 => "Selamat pagi",
            11..=14 => "Selamat siang",
            15..=17 => "Selamat sore",
            _ => "Selamat malam",
        };
        let pesan = format!("{salam}, {user}!");
        self.email.kirim(user, &pesan)?;
        Ok(pesan)
    }
}

// Implementasi "asli"
struct SmtpPalsu;
impl PengirimEmail for SmtpPalsu {
    fn kirim(&self, ke: &str, pesan: &str) -> Result<(), String> {
        println!("[SMTP] ke {ke}: {pesan}");
        Ok(())
    }
}
struct JamSistem;
impl Jam for JamSistem {
    fn jam_sekarang(&self) -> u32 {
        let detik = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        ((detik / 3600) % 24) as u32 // UTC
    }
}

// ---------------- PROPERTY TESTING (mini) ----------------
pub fn balik_string(s: &str) -> String {
    s.chars().rev().collect()
}

pub fn urutkan(mut v: Vec<i32>) -> Vec<i32> {
    v.sort();
    v
}

/// PRNG sederhana (xorshift) supaya tidak butuh crate `rand`
pub struct Acak(u64);
impl Acak {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn vec_i32(&mut self) -> Vec<i32> {
        let n = (self.next() % 20) as usize;
        (0..n).map(|_| (self.next() % 200) as i32 - 100).collect()
    }
    pub fn string(&mut self) -> String {
        let n = (self.next() % 15) as usize;
        (0..n).map(|_| char::from(b'a' + (self.next() % 26) as u8)).collect()
    }
}

fn main() {
    let n = Notifikasi::new(&SmtpPalsu, &JamSistem);
    println!("{:?}", n.sapa("jaka"));
    println!("balik 'rust' = {}", balik_string("rust"));
    println!("Jalankan test: cargo test --bin 25_mocking_property_testing");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    // Mock: mencatat panggilan (pakai RefCell karena method kirim menerima &self)
    struct MockEmail {
        terkirim: RefCell<Vec<(String, String)>>,
        gagal: bool,
    }
    impl PengirimEmail for MockEmail {
        fn kirim(&self, ke: &str, pesan: &str) -> Result<(), String> {
            if self.gagal {
                return Err("server down".into());
            }
            self.terkirim.borrow_mut().push((ke.into(), pesan.into()));
            Ok(())
        }
    }

    // Stub: jam yang bisa diatur
    struct JamTetap(u32);
    impl Jam for JamTetap {
        fn jam_sekarang(&self) -> u32 {
            self.0
        }
    }

    #[test]
    fn sapa_pagi_dan_email_terkirim() {
        let mock = MockEmail { terkirim: RefCell::new(vec![]), gagal: false };
        let jam = JamTetap(8);
        let n = Notifikasi::new(&mock, &jam);
        assert_eq!(n.sapa("ani").unwrap(), "Selamat pagi, ani!");
        let log = mock.terkirim.borrow();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].0, "ani");
    }

    #[test]
    fn sapa_malam() {
        let mock = MockEmail { terkirim: RefCell::new(vec![]), gagal: false };
        let n = Notifikasi::new(&mock, &JamTetap(21));
        assert!(n.sapa("budi").unwrap().starts_with("Selamat malam"));
    }

    #[test]
    fn email_gagal_error_diteruskan() {
        let mock = MockEmail { terkirim: RefCell::new(vec![]), gagal: true };
        let n = Notifikasi::new(&mock, &JamTetap(12));
        assert_eq!(n.sapa("caca"), Err("server down".to_string()));
    }

    // ---- property: membalik 2x = string asal ----
    #[test]
    fn prop_balik_dua_kali_sama() {
        let mut rng = Acak::new(42);
        for _ in 0..500 {
            let s = rng.string();
            assert_eq!(balik_string(&balik_string(&s)), s, "gagal untuk input {s:?}");
        }
    }

    // ---- property: hasil sort terurut, panjang sama, elemen sama ----
    #[test]
    fn prop_sort() {
        let mut rng = Acak::new(7);
        for _ in 0..500 {
            let v = rng.vec_i32();
            let hasil = urutkan(v.clone());
            assert_eq!(hasil.len(), v.len());
            assert!(hasil.windows(2).all(|w| w[0] <= w[1]), "tidak terurut: {hasil:?}");
            let mut a = v.clone();
            a.sort_unstable();
            assert_eq!(a, hasil);
        }
    }

    // Dengan crate proptest kodenya kurang lebih:
    // proptest! {
    //     #[test]
    //     fn balik_dua_kali(s in ".*") {
    //         prop_assert_eq!(balik_string(&balik_string(&s)), s);
    //     }
    // }
}
