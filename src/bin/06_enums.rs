// ============================================================
// 06. ENUMS
// roadmap: Language Basics -> Constructs -> Enums
// Jalankan: cargo run --bin 06_enums
// ============================================================
// Enum di Rust = "algebraic data type": tiap varian bisa membawa data berbeda.
// Jauh lebih kuat dari Enum di Python/Java.

// Enum sederhana (seperti konstanta bernama)
#[derive(Debug, Clone, Copy, PartialEq)]
enum Arah {
    Utara,
    Timur,
    Selatan,
    Barat,
}

// Enum dengan nilai diskriminan eksplisit
#[derive(Debug)]
enum HttpStatus {
    Ok = 200,
    NotFound = 404,
    ServerError = 500,
}

// Enum dengan data (tiap varian beda bentuk)
#[derive(Debug)]
enum Pesan {
    Keluar,                        // tanpa data
    Pindah { x: i32, y: i32 },     // seperti struct
    Tulis(String),                 // tuple satu elemen
    UbahWarna(u8, u8, u8),         // tuple banyak elemen
}

// Enum juga bisa punya method lewat impl
impl Arah {
    fn putar_kanan(self) -> Arah {
        match self {
            Arah::Utara => Arah::Timur,
            Arah::Timur => Arah::Selatan,
            Arah::Selatan => Arah::Barat,
            Arah::Barat => Arah::Utara,
        }
    }
}

impl Pesan {
    fn proses(&self) {
        match self {
            Pesan::Keluar => println!("keluar"),
            Pesan::Pindah { x, y } => println!("pindah ke {x},{y}"),
            Pesan::Tulis(t) => println!("tulis: {t}"),
            Pesan::UbahWarna(r, g, b) => println!("warna: #{r:02x}{g:02x}{b:02x}"),
        }
    }
}

// Enum rekursif butuh Box (ukuran harus diketahui saat compile)
#[derive(Debug)]
enum Ekspresi {
    Angka(f64),
    Tambah(Box<Ekspresi>, Box<Ekspresi>),
    Kali(Box<Ekspresi>, Box<Ekspresi>),
}

fn hitung(e: &Ekspresi) -> f64 {
    match e {
        Ekspresi::Angka(n) => *n,
        Ekspresi::Tambah(a, b) => hitung(a) + hitung(b),
        Ekspresi::Kali(a, b) => hitung(a) * hitung(b),
    }
}

fn main() {
    let a = Arah::Utara;
    println!("{:?} -> {:?}", a, a.putar_kanan());
    println!("sama? {}", a == Arah::Utara); // butuh derive PartialEq

    // Enum ke angka
    println!("{:?} = {}", HttpStatus::NotFound, HttpStatus::NotFound as i32);
    println!("{}", HttpStatus::Ok as i32 + HttpStatus::ServerError as i32);

    let pesan = [
        Pesan::Keluar,
        Pesan::Pindah { x: 1, y: 2 },
        Pesan::Tulis(String::from("halo")),
        Pesan::UbahWarna(255, 128, 0),
    ];
    for p in &pesan {
        p.proses();
    }

    // (2 + 3) * 4
    let expr = Ekspresi::Kali(
        Box::new(Ekspresi::Tambah(
            Box::new(Ekspresi::Angka(2.0)),
            Box::new(Ekspresi::Angka(3.0)),
        )),
        Box::new(Ekspresi::Angka(4.0)),
    );
    println!("{:?} = {}", expr, hitung(&expr));

    // ENUM BAWAAN PALING PENTING:
    // Option<T> { Some(T), None }     -> pengganti null
    // Result<T, E> { Ok(T), Err(E) }  -> pengganti exception
    // (detail di 19_option_result.rs)
    let x: Option<i32> = None;
    let y: Result<i32, String> = Err("gagal".into());
    println!("{:?} {:?}", x, y);
}
