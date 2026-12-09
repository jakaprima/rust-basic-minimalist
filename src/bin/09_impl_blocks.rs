// ============================================================
// 09. IMPL BLOCKS
// roadmap: Language Basics -> Constructs -> Impl Blocks
// Jalankan: cargo run --bin 09_impl_blocks
// ============================================================
// `impl Tipe { ... }`          -> inherent impl: method milik tipe itu sendiri
// `impl Trait for Tipe { ... }` -> trait impl: memenuhi kontrak trait
// Satu tipe boleh punya BANYAK impl block.

#[derive(Debug)]
struct RekeningBank {
    pemilik: String,
    saldo: f64,
}

// ---------- INHERENT IMPL ----------
impl RekeningBank {
    // associated constant
    const BUNGA: f64 = 0.05;

    // associated function = constructor (konvensi nama: new)
    fn new(pemilik: &str) -> Self {
        Self {
            pemilik: pemilik.to_string(),
            saldo: 0.0,
        }
    }

    // getter
    fn saldo(&self) -> f64 {
        self.saldo
    }

    fn setor(&mut self, jumlah: f64) {
        self.saldo += jumlah;
    }

    fn tarik(&mut self, jumlah: f64) -> Result<(), String> {
        if jumlah > self.saldo {
            return Err(format!("Saldo {} tidak cukup untuk tarik {}", self.saldo, jumlah));
        }
        self.saldo -= jumlah;
        Ok(())
    }
}

// impl block kedua untuk tipe yang sama (boleh, biasanya untuk mengelompokkan)
impl RekeningBank {
    fn tambah_bunga(&mut self) {
        self.saldo += self.saldo * Self::BUNGA;
    }
}

// ---------- TRAIT IMPL ----------
impl Default for RekeningBank {
    fn default() -> Self {
        Self::new("anonim")
    }
}

impl std::fmt::Display for RekeningBank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rekening {} | saldo Rp{:.2}", self.pemilik, self.saldo)
    }
}

// Drop = destructor, otomatis dipanggil saat value keluar dari scope
impl Drop for RekeningBank {
    fn drop(&mut self) {
        println!("[drop] rekening {} ditutup", self.pemilik);
    }
}

// ---------- BUILDER PATTERN (pengganti default/keyword argument) ----------
#[derive(Debug)]
struct Config {
    host: String,
    port: u16,
    debug: bool,
}

struct ConfigBuilder {
    host: String,
    port: u16,
    debug: bool,
}

impl ConfigBuilder {
    fn new() -> Self {
        Self {
            host: "localhost".into(),
            port: 8080,
            debug: false,
        }
    }
    fn host(mut self, h: &str) -> Self {
        self.host = h.into();
        self
    }
    fn port(mut self, p: u16) -> Self {
        self.port = p;
        self
    }
    fn debug(mut self, d: bool) -> Self {
        self.debug = d;
        self
    }
    fn build(self) -> Config {
        Config {
            host: self.host,
            port: self.port,
            debug: self.debug,
        }
    }
}

fn main() {
    let mut r = RekeningBank::new("Jaka");
    r.setor(1000.0);
    r.tambah_bunga();
    println!("{r}");
    match r.tarik(5000.0) {
        Ok(()) => println!("berhasil tarik"),
        Err(e) => println!("error: {e}"),
    }
    r.tarik(50.0).unwrap();
    println!("saldo sekarang {}", r.saldo());
    println!("bunga: {}", RekeningBank::BUNGA);

    {
        let d = RekeningBank::default();
        println!("{d}");
    } // <- d di-drop di sini

    let cfg = ConfigBuilder::new().host("0.0.0.0").port(3000).debug(true).build();
    println!("{:?}", cfg);
    println!("main selesai");
} // <- r di-drop di sini
