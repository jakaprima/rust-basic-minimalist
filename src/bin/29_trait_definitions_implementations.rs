// ============================================================
// 29. TRAIT DEFINITIONS & IMPLEMENTATIONS (lanjutan dari 08)
// roadmap: Traits & Generics
// Jalankan: cargo run --bin 29_trait_definitions_implementations
// ============================================================
// Topik: default method, supertrait, trait object (dyn) vs generic, operator overloading,
// blanket implementation, orphan rule, From/Into, Iterator custom, derive.

use std::collections::HashMap;
use std::fmt;
use std::ops::{Add, Index, Mul, Neg};

// ---------- SUPERTRAIT ----------
// Trait `Cetak` mewajibkan tipe juga implement Display
trait Cetak: fmt::Display {
    fn cetak_bingkai(&self) {
        let isi = self.to_string(); // bisa pakai to_string karena Display
        let garis = "*".repeat(isi.len() + 4);
        println!("{garis}\n* {isi} *\n{garis}");
    }
}

// ---------- OPERATOR OVERLOADING ----------
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Vektor {
    x: f64,
    y: f64,
}

impl Add for Vektor {
    type Output = Vektor;
    fn add(self, o: Vektor) -> Vektor {
        Vektor { x: self.x + o.x, y: self.y + o.y }
    }
}
impl Mul<f64> for Vektor {
    // Vektor * skalar
    type Output = Vektor;
    fn mul(self, k: f64) -> Vektor {
        Vektor { x: self.x * k, y: self.y * k }
    }
}
impl Neg for Vektor {
    type Output = Vektor;
    fn neg(self) -> Vektor {
        Vektor { x: -self.x, y: -self.y }
    }
}
impl fmt::Display for Vektor {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "<{}, {}>", self.x, self.y)
    }
}
impl Cetak for Vektor {} // pakai default method saja

// ---------- INDEX ----------
struct Kamus(HashMap<String, String>);
impl Index<&str> for Kamus {
    type Output = String;
    fn index(&self, k: &str) -> &String {
        self.0.get(k).expect("kata tidak ada")
    }
}

// ---------- FROM / INTO ----------
struct Celsius(f64);
struct Fahrenheit(f64);
impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}
// Implement From otomatis memberikan Into (blanket impl di std)

// ---------- ITERATOR CUSTOM ----------
struct Fibonacci {
    a: u64,
    b: u64,
}
impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let r = self.a;
        self.a = self.b;
        self.b += r;
        Some(r)
    }
}
fn fibonacci() -> Fibonacci {
    Fibonacci { a: 0, b: 1 }
}

// ---------- BLANKET IMPLEMENTATION ----------
// Implement trait untuk SEMUA tipe yang memenuhi syarat
trait Teriak {
    fn teriak(&self) -> String;
}
impl<T: fmt::Display> Teriak for T {
    fn teriak(&self) -> String {
        self.to_string().to_uppercase() + "!!!"
    }
}

// ---------- TRAIT OBJECT vs GENERIC ----------
trait Bentuk {
    fn luas(&self) -> f64;
    fn nama(&self) -> &'static str {
        "bentuk"
    }
}
struct Kotak(f64);
struct Bulat(f64);
impl Bentuk for Kotak {
    fn luas(&self) -> f64 {
        self.0 * self.0
    }
    fn nama(&self) -> &'static str {
        "kotak"
    }
}
impl Bentuk for Bulat {
    fn luas(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}

// Static dispatch: compiler membuat versi khusus per tipe (monomorphization) -> cepat
fn total_luas_generic<T: Bentuk>(xs: &[T]) -> f64 {
    xs.iter().map(|b| b.luas()).sum()
}
// Dynamic dispatch: lewat vtable saat runtime -> fleksibel (tipe campur)
fn total_luas_dyn(xs: &[Box<dyn Bentuk>]) -> f64 {
    xs.iter().map(|b| b.luas()).sum()
}

// ORPHAN RULE: kamu hanya boleh `impl Trait for Tipe` jika Trait ATAU Tipe milik crate-mu.
// impl fmt::Display for Vec<i32> {} // ERROR: keduanya dari std
// Solusi: newtype pattern
struct DaftarAngka(Vec<i32>);
impl fmt::Display for DaftarAngka {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s: Vec<String> = self.0.iter().map(|x| x.to_string()).collect();
        write!(f, "[{}]", s.join(" | "))
    }
}

fn main() {
    let a = Vektor { x: 1.0, y: 2.0 };
    let b = Vektor { x: 3.0, y: -1.0 };
    println!("a+b={} a*3={} -a={}", a + b, a * 3.0, -a);
    println!("default = {:?}", Vektor::default());
    a.cetak_bingkai();

    let mut m = HashMap::new();
    m.insert("rust".to_string(), "bahasa pemrograman".to_string());
    let kamus = Kamus(m);
    println!("kamus['rust'] = {}", kamus["rust"]);

    let f: Fahrenheit = Celsius(100.0).into();
    println!("100C = {}F", f.0);

    let fib: Vec<u64> = fibonacci().take(10).collect();
    println!("fibonacci: {:?}", fib);
    let genap: u64 = fibonacci().take_while(|&x| x < 100).filter(|x| x % 2 == 0).sum();
    println!("jumlah fib genap < 100 = {genap}");

    println!("{}", "halo".teriak());
    println!("{}", 42_i32.teriak());

    let kotak = [Kotak(2.0), Kotak(3.0)];
    println!("generic: {}", total_luas_generic(&kotak));
    let campur: Vec<Box<dyn Bentuk>> = vec![Box::new(Kotak(1.0)), Box::new(Bulat(1.0))];
    println!("dyn: {:.3}", total_luas_dyn(&campur));
    for c in &campur {
        println!("- {} luas {:.2}", c.nama(), c.luas());
    }

    println!("{}", DaftarAngka(vec![1, 2, 3]));
}
