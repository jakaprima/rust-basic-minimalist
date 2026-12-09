// ============================================================
// 31. GENERICS & TYPE-LEVEL PROGRAMMING
// roadmap: Traits & Generics
// Jalankan: cargo run --bin 31_generics_type_level
// ============================================================
// Generic = tulis kode sekali untuk banyak tipe. Di Rust generic di-"monomorphize":
// compiler membuat salinan kode khusus untuk tiap tipe -> ZERO-COST (tanpa overhead runtime).
//
// Type-level programming = memakai SISTEM TIPE untuk menjamin kebenaran saat compile:
// PhantomData, typestate pattern, const generics, marker trait.

use std::fmt::Debug;
use std::marker::PhantomData;

// ---------- GENERIC STRUCT & ENUM ----------
#[derive(Debug)]
struct Titik<T> {
    x: T,
    y: T,
}
impl<T: Copy + std::ops::Add<Output = T>> Titik<T> {
    fn jumlah(&self) -> T {
        self.x + self.y
    }
}
// impl khusus untuk satu tipe konkret
impl Titik<f64> {
    fn jarak_dari_nol(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

// Dua parameter tipe berbeda
#[derive(Debug)]
struct Pasang<A, B> {
    kiri: A,
    kanan: B,
}
impl<A, B> Pasang<A, B> {
    fn tukar(self) -> Pasang<B, A> {
        Pasang { kiri: self.kanan, kanan: self.kiri }
    }
}

// Enum generic (seperti Option & Result di std)
#[derive(Debug)]
enum Mungkin<T> {
    Ada(T),
    Kosong,
}

// Generic stack
#[derive(Debug, Default)]
struct Stack<T> {
    items: Vec<T>,
}
impl<T: Debug> Stack<T> {
    fn push(&mut self, x: T) -> &mut Self {
        self.items.push(x);
        self // return &mut Self -> bisa di-chain
    }
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
}

// ---------- CONST GENERICS ----------
// Parameter generic berupa NILAI (bukan tipe), misal panjang array
#[derive(Debug)]
struct Matriks<const R: usize, const C: usize> {
    data: [[i32; C]; R],
}
impl<const R: usize, const C: usize> Matriks<R, C> {
    fn transpose(&self) -> Matriks<C, R> {
        let mut data = [[0; R]; C];
        for i in 0..R {
            for j in 0..C {
                data[j][i] = self.data[i][j];
            }
        }
        Matriks { data }
    }
}
fn jumlah_array<const N: usize>(arr: [i32; N]) -> i32 {
    arr.iter().sum()
}

// ---------- PHANTOMDATA: satuan di level tipe ----------
// Mencegah menjumlahkan Meter dengan Detik, tanpa biaya runtime (PhantomData ukurannya 0)
#[derive(Debug, Clone, Copy)]
struct Meter;
#[derive(Debug, Clone, Copy)]
struct Detik;

#[derive(Debug, Clone, Copy)]
struct Besaran<Satuan> {
    nilai: f64,
    _satuan: PhantomData<Satuan>,
}
impl<S> Besaran<S> {
    fn new(nilai: f64) -> Self {
        Self { nilai, _satuan: PhantomData }
    }
}
impl<S> std::ops::Add for Besaran<S> {
    type Output = Besaran<S>;
    fn add(self, o: Self) -> Self {
        Besaran::new(self.nilai + o.nilai)
    }
}

// ---------- TYPESTATE PATTERN ----------
// State disimpan di TIPE. Method yang tidak valid untuk state tertentu tidak bisa dipanggil
// -> kesalahan urutan dicegah oleh compiler.
struct Draft;
struct Review;
struct Terbit;

struct Artikel<State> {
    isi: String,
    _state: PhantomData<State>,
}
impl Artikel<Draft> {
    fn baru() -> Self {
        Artikel { isi: String::new(), _state: PhantomData }
    }
    fn tulis(mut self, t: &str) -> Self {
        self.isi.push_str(t);
        self
    }
    fn ajukan(self) -> Artikel<Review> {
        Artikel { isi: self.isi, _state: PhantomData }
    }
}
impl Artikel<Review> {
    fn setujui(self) -> Artikel<Terbit> {
        Artikel { isi: self.isi, _state: PhantomData }
    }
    fn tolak(self) -> Artikel<Draft> {
        Artikel { isi: self.isi, _state: PhantomData }
    }
}
impl Artikel<Terbit> {
    fn isi(&self) -> &str {
        &self.isi
    }
}

// ---------- MARKER TRAIT ----------
trait BolehDisimpan {}
impl BolehDisimpan for String {}
impl BolehDisimpan for i64 {}
fn simpan<T: BolehDisimpan + Debug>(x: T) {
    println!("disimpan: {:?}", x);
}

fn main() {
    let ti = Titik { x: 3, y: 4 };
    let tf = Titik { x: 3.0, y: 4.0 };
    println!("{:?} jumlah={} | {:?} jarak={}", ti, ti.jumlah(), tf, tf.jarak_dari_nol());
    // ti.jarak_dari_nol(); // ERROR: hanya ada untuk Titik<f64>

    let p = Pasang { kiri: "satu", kanan: 1 };
    println!("{:?} -> {:?}", p, Pasang { kiri: 0, kanan: 0 }.tukar());
    println!("{:?}", p.tukar());

    let m1: Mungkin<i32> = Mungkin::Ada(5);
    let m2: Mungkin<&str> = Mungkin::Kosong;
    println!("{:?} {:?}", m1, m2);

    let mut s: Stack<&str> = Stack::default();
    s.push("a").push("b").push("c");
    let atas = s.pop();
    println!("pop={:?} sisa={:?}", atas, s);

    let m = Matriks { data: [[1, 2, 3], [4, 5, 6]] }; // 2x3
    println!("{:?}\n-> {:?}", m, m.transpose()); // 3x2
    println!("jumlah_array = {} {}", jumlah_array([1, 2, 3]), jumlah_array([10; 5]));

    let jarak = Besaran::<Meter>::new(100.0) + Besaran::new(50.0);
    let waktu = Besaran::<Detik>::new(10.0);
    println!("jarak={}m waktu={}s kecepatan={}m/s", jarak.nilai, waktu.nilai, jarak.nilai / waktu.nilai);
    // let salah = jarak + waktu; // ERROR: mismatched types Besaran<Meter> vs Besaran<Detik>
    println!("ukuran PhantomData = {} byte", std::mem::size_of::<PhantomData<Meter>>());

    let artikel = Artikel::baru().tulis("Belajar typestate").ajukan();
    // artikel.isi(); // ERROR: isi() hanya ada saat Terbit
    let artikel = artikel.tolak().tulis(" (revisi)").ajukan().setujui();
    println!("terbit: {}", artikel.isi());

    simpan(String::from("teks"));
    simpan(99_i64);
    // simpan(1.5); // ERROR: f64 tidak implement BolehDisimpan
}
