// ============================================================
// 32. EXPLICIT LIFETIME ANNOTATIONS
// roadmap: Lifetimes & Borrow Checker
// Jalankan: cargo run --bin 32_explicit_lifetime_annotations
// ============================================================
//
// LIFETIME = rentang waktu (scope) sebuah reference valid.
// Tiap reference punya lifetime. Biasanya compiler bisa menebak (elision, file 33),
// tapi kadang kita harus MENULISKAN hubungan antar lifetime secara eksplisit: 'a, 'b, ...
//
// Anotasi lifetime TIDAK mengubah berapa lama data hidup.
// Ia hanya MENJELASKAN ke compiler hubungan antar reference,
// supaya borrow checker bisa memastikan tidak ada dangling reference.

// ---------- LIFETIME DI FUNCTION ----------
// Tanpa 'a -> ERROR: compiler tidak tahu return-nya meminjam dari x atau y.
// Dengan 'a: "hasil hidup paling tidak selama x DAN y sama-sama masih hidup"
fn terpanjang<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

// Return hanya bergantung pada x -> y tidak perlu 'a
fn pertama<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

// Dua lifetime berbeda
fn pilih_kiri<'a, 'b>(kiri: &'a [i32], _kanan: &'b [i32]) -> &'a i32 {
    &kiri[0]
}

// ---------- LIFETIME DI STRUCT ----------
// Struct yang MENYIMPAN reference wajib diberi lifetime:
// "Kutipan tidak boleh hidup lebih lama dari teks yang dikutip"
#[derive(Debug)]
struct Kutipan<'a> {
    bagian: &'a str,
}

impl<'a> Kutipan<'a> {
    fn new(teks: &'a str) -> Self {
        let bagian = teks.split('.').next().unwrap_or("");
        Kutipan { bagian }
    }
    // return meminjam dari self -> lifetime ikut self (elision)
    fn isi(&self) -> &str {
        self.bagian
    }
    // return meminjam dari data asli ('a), bukan dari &self
    fn isi_asli(&self) -> &'a str {
        self.bagian
    }
}

// Parser sederhana: menyimpan reference ke input, mengembalikan potongan dari input
struct Tokenizer<'a> {
    sisa: &'a str,
}
impl<'a> Iterator for Tokenizer<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let s = self.sisa.trim_start();
        if s.is_empty() {
            return None;
        }
        let akhir = s.find(' ').unwrap_or(s.len());
        let (token, sisa) = s.split_at(akhir);
        self.sisa = sisa;
        Some(token)
    }
}

// ---------- 'static ----------
// 'static = hidup selama program berjalan. String literal selalu &'static str.
const SALAM: &'static str = "halo";
fn pesan_error(kode: u8) -> &'static str {
    match kode {
        1 => "tidak ditemukan",
        _ => "tidak diketahui",
    }
}

// ---------- LIFETIME + GENERIC + TRAIT BOUND ----------
fn terpanjang_dengan_info<'a, T: std::fmt::Display>(x: &'a str, y: &'a str, info: T) -> &'a str {
    println!("info: {info}");
    terpanjang(x, y)
}

// T: 'a -> semua reference di dalam T harus hidup minimal selama 'a
struct Pembungkus<'a, T: 'a> {
    isi: &'a T,
}

fn main() {
    let s1 = String::from("panjang sekali");
    let hasil;
    {
        let s2 = String::from("pendek");
        hasil = terpanjang(s1.as_str(), s2.as_str());
        println!("terpanjang: {hasil}");
    }
    // println!("{hasil}"); // ERROR: s2 sudah di-drop, padahal hasil mungkin meminjam s2

    let a = String::from("A");
    let p;
    {
        let b = String::from("BBB");
        p = pertama(&a, &b); // aman: hasil hanya terikat ke a
    }
    println!("pertama: {p}");

    let v1 = vec![7, 8];
    let v2 = vec![9];
    println!("pilih_kiri: {}", pilih_kiri(&v1, &v2));

    let novel = String::from("Panggil aku Ishmael. Beberapa tahun lalu...");
    let k = Kutipan::new(&novel);
    println!("{:?} | isi={} | asli={}", k, k.isi(), k.isi_asli());

    let input = String::from("let x = 10 ;");
    let tokens: Vec<&str> = Tokenizer { sisa: &input }.collect();
    println!("tokens: {:?}", tokens);

    println!("{SALAM} {}", pesan_error(1));
    println!("{}", terpanjang_dengan_info("abc", "de", 42));

    let angka = 5;
    let w = Pembungkus { isi: &angka };
    println!("pembungkus: {}", w.isi);

    // TIPS:
    // - Kalau bingung soal lifetime, sering solusinya: kembalikan data OWNED (String, Vec)
    //   daripada reference, atau clone. Optimasi belakangan.
    // - Struct yang menyimpan &T cocok untuk "view" sementara (parser, iterator).
}
