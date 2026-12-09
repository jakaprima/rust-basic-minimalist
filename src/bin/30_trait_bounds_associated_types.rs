// ============================================================
// 30. TRAIT BOUNDS AND ASSOCIATED TYPES
// roadmap: Traits & Generics
// Jalankan: cargo run --bin 30_trait_bounds_associated_types
// ============================================================

use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;
use std::ops::Add;

// ---------- TRAIT BOUND: 3 cara penulisan ----------
// 1. inline
fn cetak_dua<T: Display>(a: T, b: T) {
    println!("{a} & {b}");
}
// 2. impl Trait (syntax sugar, untuk parameter sederhana)
fn cetak(x: impl Display) {
    println!("-> {x}");
}
// 3. where clause (lebih rapi untuk bound yang banyak)
fn ringkas<K, V>(m: &HashMap<K, V>) -> String
where
    K: Debug + Eq + Hash + Ord,
    V: Display,
{
    let mut keys: Vec<&K> = m.keys().collect();
    keys.sort();
    keys.iter().map(|k| format!("{:?}={}", k, m[*k])).collect::<Vec<_>>().join(", ")
}

// Banyak bound: T harus bisa dijumlah, di-copy, dan punya nilai default
fn jumlahkan<T>(xs: &[T]) -> T
where
    T: Add<Output = T> + Copy + Default,
{
    xs.iter().fold(T::default(), |acc, &x| acc + x)
}

// Bound pada return: impl Trait sebagai return type
fn angka_genap(batas: u32) -> impl Iterator<Item = u32> {
    (0..batas).filter(|x| x % 2 == 0)
}

// Fungsi terbesar generik
fn terbesar<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    let mut it = xs.iter();
    let mut maks = *it.next()?;
    for &x in it {
        if x > maks {
            maks = x;
        }
    }
    Some(maks)
}

// ---------- ASSOCIATED TYPES ----------
// Trait dengan "tipe placeholder" yang ditentukan oleh implementor.
// Contoh terkenal: Iterator { type Item; }
trait Wadah {
    type Isi; // associated type
    const KAPASITAS: usize; // associated constant

    fn ambil(&self, i: usize) -> Option<&Self::Isi>;
    fn masukkan(&mut self, x: Self::Isi) -> Result<(), Self::Isi>;
    fn pertama(&self) -> Option<&Self::Isi> {
        self.ambil(0)
    }
}

struct RakBuku {
    buku: Vec<String>,
}
impl Wadah for RakBuku {
    type Isi = String;
    const KAPASITAS: usize = 2;

    fn ambil(&self, i: usize) -> Option<&String> {
        self.buku.get(i)
    }
    fn masukkan(&mut self, x: String) -> Result<(), String> {
        if self.buku.len() >= Self::KAPASITAS {
            return Err(x); // kembalikan barang kalau penuh
        }
        self.buku.push(x);
        Ok(())
    }
}

// Fungsi generik atas Wadah apa pun, dengan bound pada associated type
fn tampilkan_pertama<W>(w: &W)
where
    W: Wadah,
    W::Isi: Debug,
{
    println!("pertama: {:?} (kapasitas {})", w.pertama(), W::KAPASITAS);
}

// ASSOCIATED TYPE vs GENERIC PARAMETER
// - Associated type: SATU implementasi per tipe (Iterator for X hanya punya 1 Item)
// - Generic param  : BANYAK implementasi per tipe (From<A> for X, From<B> for X)
trait Konversi<T> {
    fn konversi(&self) -> T;
}
struct Angka(i32);
impl Konversi<String> for Angka {
    fn konversi(&self) -> String {
        format!("#{}", self.0)
    }
}
impl Konversi<f64> for Angka {
    fn konversi(&self) -> f64 {
        self.0 as f64 / 2.0
    }
}

// Conditional method: method hanya ada jika T memenuhi bound
struct Pasangan<T> {
    a: T,
    b: T,
}
impl<T> Pasangan<T> {
    fn new(a: T, b: T) -> Self {
        Self { a, b }
    }
}
impl<T: PartialOrd + Display> Pasangan<T> {
    fn cetak_terbesar(&self) {
        if self.a >= self.b {
            println!("terbesar a = {}", self.a);
        } else {
            println!("terbesar b = {}", self.b);
        }
    }
}

fn main() {
    cetak_dua(1, 2);
    cetak("impl Trait");
    let mut m = HashMap::new();
    m.insert("b", 2);
    m.insert("a", 1);
    println!("{}", ringkas(&m));

    println!("jumlah i32 = {}", jumlahkan(&[1, 2, 3]));
    println!("jumlah f64 = {}", jumlahkan(&[0.5, 1.5]));
    println!("genap: {:?}", angka_genap(10).collect::<Vec<_>>());
    println!("terbesar: {:?} {:?} {:?}", terbesar(&[3, 9, 2]), terbesar(&['x', 'b']), terbesar::<i32>(&[]));

    let mut rak = RakBuku { buku: vec![] };
    println!("{:?}", rak.masukkan("Rust Book".into()));
    println!("{:?}", rak.masukkan("Rustonomicon".into()));
    println!("{:?}", rak.masukkan("Buku ketiga".into())); // Err: penuh
    tampilkan_pertama(&rak);

    let n = Angka(7);
    let s: String = n.konversi();
    let f: f64 = n.konversi();
    println!("{s} {f}");

    Pasangan::new(3, 8).cetak_terbesar();
    Pasangan::new("zebra", "apel").cetak_terbesar();
}
