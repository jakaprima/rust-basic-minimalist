// ============================================================
// 33. LIFETIME ELISION RULES
// roadmap: Lifetimes & Borrow Checker
// Jalankan: cargo run --bin 33_lifetime_elision_rules
// ============================================================
//
// "Elision" = lifetime boleh TIDAK ditulis karena compiler bisa menyimpulkan
// dengan 3 aturan berikut (untuk function & method):
//
// ATURAN 1: Setiap parameter reference mendapat lifetime sendiri-sendiri.
//           fn f(x: &str, y: &str)  ==>  fn f<'a, 'b>(x: &'a str, y: &'b str)
//
// ATURAN 2: Jika HANYA ADA SATU lifetime input, lifetime itu dipakai untuk semua output.
//           fn f(x: &str) -> &str   ==>  fn f<'a>(x: &'a str) -> &'a str
//
// ATURAN 3: Jika ada &self atau &mut self (method), lifetime self dipakai untuk semua output.
//           fn f(&self, x: &str) -> &str  ==>  output ikut lifetime &self
//
// Jika setelah 3 aturan masih ada output yang lifetime-nya tidak jelas -> WAJIB tulis manual.

// Aturan 2: satu input -> output ikut input
fn kata_pertama(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
// versi eksplisit (identik dengan di atas)
fn kata_pertama_eksplisit<'a>(s: &'a str) -> &'a str {
    s.split_whitespace().next().unwrap_or("")
}

// Aturan 1 saja, tidak ada output reference -> tidak perlu tulis apa pun
fn sama_panjang(a: &str, b: &str) -> bool {
    a.len() == b.len()
}

// Dua input + output reference -> elision GAGAL, harus eksplisit
// fn lebih_panjang(a: &str, b: &str) -> &str { ... }  // ERROR: missing lifetime specifier
fn lebih_panjang<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() {
        a
    } else {
        b
    }
}

struct Dokumen {
    judul: String,
    isi: String,
}

impl Dokumen {
    // Aturan 3: output ikut &self, walaupun ada parameter reference lain
    fn cari_baris(&self, kata: &str) -> &str {
        self.isi.lines().find(|l| l.contains(kata)).unwrap_or("")
    }

    // Kalau output justru berasal dari parameter (bukan self), aturan 3 SALAH tebak
    // -> harus ditulis eksplisit:
    fn pilih_label<'a>(&self, label: &'a str) -> &'a str {
        if self.judul.is_empty() {
            "tanpa-judul"
        } else {
            label
        }
    }
}

// Elision juga berlaku di impl header & tipe: '_ (anonymous lifetime)
struct Pembaca<'a> {
    data: &'a [u8],
}
impl Pembaca<'_> {
    fn panjang(&self) -> usize {
        self.data.len()
    }
}
fn buat_pembaca(data: &[u8]) -> Pembaca<'_> {
    // '_ = "lifetime yang disimpulkan (dari data)"
    Pembaca { data }
}

fn main() {
    let teks = String::from("rust itu aman");
    println!("{} {}", kata_pertama(&teks), kata_pertama_eksplisit(&teks));
    println!("sama panjang? {}", sama_panjang("abc", "xyz"));
    println!("lebih panjang: {}", lebih_panjang("hello", "hi"));

    let doc = Dokumen {
        judul: "Catatan".into(),
        isi: "baris satu\nbaris tentang rust\nbaris tiga".into(),
    };
    println!("cari: {}", doc.cari_baris("rust"));
    let label;
    {
        let l = String::from("label-sementara");
        label = doc.pilih_label("label-statis"); // &'static str -> aman di luar block
        println!("label lokal: {}", doc.pilih_label(&l));
    }
    println!("label: {label}");

    let bytes = [1u8, 2, 3];
    println!("pembaca panjang: {}", buat_pembaca(&bytes).panjang());
}
