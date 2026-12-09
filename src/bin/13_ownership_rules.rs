// ============================================================
// 13. OWNERSHIP RULES & MEMORY SAFETY
// roadmap: Language Basics -> Ownership System
// Jalankan: cargo run --bin 13_ownership_rules
// ============================================================
// Ini konsep PALING PENTING di Rust.
//
// 3 ATURAN OWNERSHIP:
// 1. Setiap value punya satu variable yang disebut OWNER.
// 2. Dalam satu waktu hanya boleh ada SATU owner.
// 3. Saat owner keluar dari scope, value otomatis di-DROP (memori dibebaskan).
//
// Hasilnya: tidak perlu free() manual (C) dan tidak perlu Garbage Collector (Python/Java).
// Bug yang dicegah compiler: use-after-free, double free, dangling pointer, memory leak (sebagian).

fn main() {
    // ---------- SCOPE ----------
    {
        let s = String::from("halo"); // s valid mulai dari sini
        println!("{s}");
    } // scope berakhir -> s di-drop otomatis
    // println!("{s}"); // ERROR: s tidak ada lagi

    // ---------- MOVE ----------
    // Tipe di heap (String, Vec, Box, ...) -> assignment = MOVE (pindah ownership)
    let s1 = String::from("rust");
    let s2 = s1; // ownership pindah ke s2, s1 tidak valid lagi
    // println!("{s1}"); // ERROR: borrow of moved value: `s1`
    println!("s2 = {s2}");

    // ---------- CLONE (deep copy eksplisit) ----------
    let s3 = s2.clone(); // data heap disalin -> dua owner berbeda
    println!("s2={s2} s3={s3}");

    // ---------- COPY ----------
    // Tipe sederhana di stack (integer, float, bool, char, tuple/array berisi Copy)
    // implement trait Copy -> assignment = salin bit, variable lama tetap valid
    let a = 5;
    let b = a;
    println!("a={a} b={b}");

    // ---------- OWNERSHIP & FUNCTION ----------
    let teks = String::from("dipindah");
    ambil_ownership(teks); // teks di-move ke function
    // println!("{teks}"); // ERROR: value moved

    let angka = 10;
    salin_nilai(angka); // i32 Copy -> angka masih valid
    println!("angka masih bisa dipakai: {angka}");

    // Function bisa mengembalikan ownership
    let s4 = berikan_ownership();
    let s5 = ambil_dan_kembalikan(s4);
    println!("s5 = {s5}");

    // Cara repot: oper ownership bolak-balik. Solusinya: BORROWING (file 14)
    let (s6, panjang) = hitung_panjang(s5);
    println!("'{s6}' panjangnya {panjang}");

    // ---------- PARTIAL MOVE ----------
    let pasangan = (String::from("kiri"), String::from("kanan"));
    let (kiri, _) = (pasangan.0, 0);
    println!("kiri={kiri}, pasangan.1 masih bisa: {}", pasangan.1);

    // ---------- MOVE DI LOOP ----------
    let v = vec![String::from("a"), String::from("b")];
    for item in v {
        // `for item in v` -> v di-move (into_iter), item adalah owner tiap elemen
        println!("{item}");
    }
    // println!("{:?}", v); // ERROR: v sudah di-move. Pakai `for item in &v` untuk pinjam.

    // ---------- DROP ORDER ----------
    let _x = Berisik("pertama");
    let _y = Berisik("kedua");
    drop(Berisik("manual")); // drop lebih awal secara manual
    println!("akhir main (drop urutan terbalik: kedua lalu pertama)");
}

fn ambil_ownership(s: String) {
    println!("function memiliki: {s}");
} // s di-drop di sini

fn salin_nilai(n: i32) {
    println!("salinan: {n}");
}

fn berikan_ownership() -> String {
    String::from("dari function")
}

fn ambil_dan_kembalikan(s: String) -> String {
    s
}

fn hitung_panjang(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

struct Berisik(&'static str);
impl Drop for Berisik {
    fn drop(&mut self) {
        println!("drop: {}", self.0);
    }
}
