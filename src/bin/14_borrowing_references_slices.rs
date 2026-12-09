// ============================================================
// 14. BORROWING, REFERENCES AND SLICES
// roadmap: Language Basics -> Ownership System
// Jalankan: cargo run --bin 14_borrowing_references_slices
// ============================================================
// Borrowing = meminjam value tanpa mengambil ownership, lewat REFERENCE (&).
//
// ATURAN BORROWING (dicek Borrow Checker saat compile):
// 1. Dalam satu waktu boleh:
//      - BANYAK immutable reference (&T),  ATAU
//      - SATU mutable reference (&mut T)
//    tapi TIDAK keduanya sekaligus.  ("many readers XOR one writer")
// 2. Reference harus selalu valid (tidak boleh dangling).
//
// Aturan 1 inilah yang mencegah DATA RACE bahkan di single thread.

fn main() {
    // ---------- IMMUTABLE REFERENCE ----------
    let s = String::from("halo dunia");
    let panjang = hitung_panjang(&s); // pinjam
    println!("'{s}' panjang {panjang}"); // s masih milik main

    let r1 = &s;
    let r2 = &s; // banyak & boleh
    println!("{r1} {r2}");

    // ---------- MUTABLE REFERENCE ----------
    let mut t = String::from("halo");
    tambah_kata(&mut t);
    println!("{t}");

    let m1 = &mut t;
    m1.push('!');
    // let m2 = &mut t; // ERROR jika m1 masih dipakai setelah ini
    println!("{m1}");
    // Setelah m1 terakhir dipakai, pinjaman selesai (NLL = Non-Lexical Lifetimes)
    let m2 = &mut t;
    m2.push('?');
    println!("{t}");

    // Contoh error klasik:
    // let mut v = vec![1, 2, 3];
    // let pertama = &v[0];   // immutable borrow
    // v.push(4);             // ERROR: mutable borrow, padahal `pertama` masih dipakai
    // println!("{pertama}"); // (push bisa realokasi memori -> pertama jadi dangling)

    // ---------- DEREFERENCE ----------
    let mut x = 5;
    {
        let rx = &mut x;
        *rx += 1; // * untuk mengakses value di balik reference
    }
    println!("x = {x}");
    // Method call otomatis dereference (auto-deref): s.len() == (&s).len()

    // ---------- DANGLING REFERENCE (dicegah) ----------
    // fn dangle() -> &String {      // ERROR: missing lifetime specifier
    //     let s = String::from("x");
    //     &s                        // s di-drop di akhir function -> reference tidak valid
    // }
    // Solusi: kembalikan String (ownership), bukan reference.

    // ---------- SLICES ----------
    // Slice = reference ke sebagian koleksi yang berurutan: &str, &[T]
    let kalimat = String::from("belajar rust itu seru");
    let kata1 = kata_pertama(&kalimat);
    println!("kata pertama: {kata1}");
    println!("slice [8..12]: {}", &kalimat[8..12]);
    println!("slice [..7]: {} | [13..]: {}", &kalimat[..7], &kalimat[13..]);

    let arr = [10, 20, 30, 40, 50];
    let bagian: &[i32] = &arr[1..4];
    println!("slice array: {:?} jumlah={}", bagian, jumlah(bagian));
    let v = vec![1, 2, 3];
    println!("Vec juga bisa jadi slice: {}", jumlah(&v)); // &Vec<i32> -> &[i32] otomatis

    // Mutable slice
    let mut data = [5, 4, 3, 2, 1];
    let (kiri, kanan) = data.split_at_mut(2);
    kiri[0] = 100;
    kanan[0] = 300;
    println!("{:?}", data);

    // TIPS: parameter function sebaiknya &str (bukan &String) dan &[T] (bukan &Vec<T>)
    // supaya bisa menerima lebih banyak jenis argumen.
    println!("{}", kata_pertama("literal juga bisa"));
}

fn hitung_panjang(s: &String) -> usize {
    s.len()
} // s keluar scope, tapi karena hanya reference, tidak ada yang di-drop

fn tambah_kata(s: &mut String) {
    s.push_str(", dunia");
}

fn kata_pertama(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn jumlah(xs: &[i32]) -> i32 {
    xs.iter().sum()
}
