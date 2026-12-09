// ============================================================
// 04. FUNCTIONS AND METHOD SYNTAX
// roadmap: Language Basics -> Syntax and Semantics
// Jalankan: cargo run --bin 04_functions_methods
// ============================================================

// Function: `fn nama(param: Tipe) -> TipeReturn`
// Tipe parameter WAJIB ditulis. Return = expression terakhir tanpa `;`
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

// `return` eksplisit untuk keluar lebih awal
fn bagi(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        return None;
    }
    Some(a / b)
}

// Function tanpa return value -> mengembalikan unit type `()`
fn sapa(nama: &str) {
    println!("Halo {nama}");
}

// Mengembalikan banyak nilai -> pakai tuple
fn min_max(data: &[i32]) -> (i32, i32) {
    let mut min = data[0];
    let mut max = data[0];
    for &x in data {
        if x < min {
            min = x;
        }
        if x > max {
            max = x;
        }
    }
    (min, max)
}

// Rust TIDAK punya default argument, *args, **kwargs, atau overloading.
// Alternatif: Option<T> untuk argumen opsional, slice &[T] untuk banyak argumen,
// atau builder pattern / struct config.
fn salam(nama: &str, sapaan: Option<&str>) -> String {
    let s = sapaan.unwrap_or("Halo");
    format!("{s}, {nama}!")
}

fn jumlahkan(angka: &[i32]) -> i32 {
    angka.iter().sum()
}

// Function sebagai parameter (higher-order function)
fn terapkan(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}
fn kuadrat(x: i32) -> i32 {
    x * x
}

// Generic + closure (Fn trait) -> lebih fleksibel dari fn pointer
fn terapkan_dua_kali<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

// Function yang mengembalikan closure
fn pengali(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x * n
}

// Function rekursif
fn faktorial(n: u64) -> u64 {
    if n <= 1 {
        1
    } else {
        n * faktorial(n - 1)
    }
}

// ---------- METHOD SYNTAX ----------
// Method = function yang didefinisikan di dalam `impl` dan parameter pertamanya self.
struct Persegi {
    sisi: f64,
}

impl Persegi {
    // Associated function (tanpa self) -> dipanggil dengan Persegi::baru(..)
    // mirip @staticmethod / constructor di Python
    fn baru(sisi: f64) -> Self {
        Self { sisi }
    }

    // &self      -> pinjam read-only     (paling umum)
    fn luas(&self) -> f64 {
        self.sisi * self.sisi
    }

    // &mut self  -> pinjam dan boleh ubah
    fn perbesar(&mut self, faktor: f64) {
        self.sisi *= faktor;
    }

    // self       -> ambil ownership (object "habis" setelah dipanggil)
    fn jadi_string(self) -> String {
        format!("Persegi sisi {}", self.sisi)
    }
}

fn main() {
    println!("tambah = {}", tambah(2, 3));
    println!("bagi = {:?} {:?}", bagi(10.0, 4.0), bagi(1.0, 0.0));
    sapa("Rust");
    println!("min_max = {:?}", min_max(&[4, -2, 9, 1]));
    println!("{}", salam("Budi", None));
    println!("{}", salam("Budi", Some("Selamat pagi")));
    println!("jumlah = {}", jumlahkan(&[1, 2, 3, 4]));
    println!("terapkan = {}", terapkan(kuadrat, 5));

    // ---------- CLOSURE (lambda) ----------
    // |param| expression
    let tambah_satu = |x: i32| x + 1;
    let kali = |a, b| a * b; // tipe di-infer
    println!("closure: {} {}", tambah_satu(1), kali(3, 4));

    // Closure bisa "menangkap" variable dari luar (capture)
    let offset = 10;
    let geser = |x| x + offset;
    println!("terapkan_dua_kali = {}", terapkan_dua_kali(geser, 1));

    let kali3 = pengali(3);
    println!("pengali(3)(7) = {}", kali3(7));
    println!("5! = {}", faktorial(5));

    // ---------- METHOD ----------
    let mut p = Persegi::baru(2.0);
    println!("luas = {}", p.luas());
    p.perbesar(1.5);
    println!("luas setelah diperbesar = {}", p.luas());
    let teks = p.jadi_string();
    println!("{teks}");
    // println!("{}", p.luas()); // ERROR: p sudah di-move oleh jadi_string(self)

    // Method chaining pada tipe bawaan
    let hasil: Vec<i32> = (1..=10).filter(|x| x % 2 == 0).map(|x| x * x).collect();
    println!("chaining: {:?}", hasil);
}
