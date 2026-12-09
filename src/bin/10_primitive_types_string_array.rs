// ============================================================
// 10. DATA STRUCTURES (1): Integer, Boolean, Float, Char, Tuple, String, Array
// roadmap: Language Basics -> Data Structures
// Jalankan: cargo run --bin 10_primitive_types_string_array
// ============================================================

fn main() {
    // ---------- INTEGER ----------
    println!("i32 range: {} .. {}", i32::MIN, i32::MAX);
    println!("u64 max  : {}", u64::MAX);
    let n: i32 = -17;
    println!("abs={} pow={} signum={}", n.abs(), n.pow(2), n.signum());
    println!("div_euclid={} rem_euclid={}", n.div_euclid(5), n.rem_euclid(5));
    // Method pada literal butuh tipe jelas: 3_i32 (bukan 3) -> kalau tidak, error "ambiguous numeric type"
    println!("max={} min={}", 3_i32.max(9), 3_i32.min(9));
    // usize = ukuran pointer (64-bit di OS 64-bit), dipakai untuk index & panjang

    // ---------- BOOLEAN ----------
    let t = true;
    let f: bool = false;
    println!("and={} or={} not={} xor={}", t && f, t || f, !t, t ^ f);
    println!("bool ke int: {}", t as i32);

    // ---------- FLOAT ----------
    let x = 2.0_f64;
    println!("sqrt={:.3} floor={} ceil={} round={}", x.sqrt(), 2.7_f64.floor(), 2.1_f64.ceil(), 2.5_f64.round());
    println!("PI={:.5} E={:.5}", std::f64::consts::PI, std::f64::consts::E);
    println!("NaN == NaN? {}", f64::NAN == f64::NAN); // false! float hanya PartialEq
    println!("0.1+0.2 = {}", 0.1 + 0.2); // presisi float, sama seperti Python

    // ---------- CHAR ----------
    // char = Unicode scalar value, 4 byte (BUKAN 1 byte seperti C)
    let c = 'ß';
    println!("{} alphabetic={} upper={:?} as u32={}", c, c.is_alphabetic(), c.to_uppercase().to_string(), c as u32);
    println!("'7' ke digit: {:?}", '7'.to_digit(10));
    println!("char dari u8: {}", 65u8 as char);

    // ---------- TUPLE ----------
    let orang: (&str, u8, f32) = ("Ani", 20, 160.5);
    println!("{} {} {}", orang.0, orang.1, orang.2);
    let (nama, umur, _) = orang;
    println!("{nama} {umur}");
    let unit = (); // tuple kosong = unit type
    println!("unit: {:?}", unit);

    // ---------- ARRAY ----------
    // ukuran tetap & diketahui saat compile, disimpan di STACK
    let mut arr: [i32; 5] = [5, 3, 1, 4, 2];
    arr[0] = 10;
    arr.sort();
    println!("{:?} len={} contains 4? {}", arr, arr.len(), arr.contains(&4));
    let matriks = [[1, 2], [3, 4]];
    println!("matriks[1][0] = {}", matriks[1][0]);
    // arr[10]; -> panic: index out of bounds (dicek runtime). Pakai .get() untuk aman:
    println!("get(10) = {:?}", arr.get(10));
    // Slice dari array
    println!("slice [1..3] = {:?}", &arr[1..3]);

    // ---------- STRING ----------
    // &str   : string slice, pinjaman, immutable (literal "..." bertipe &'static str)
    // String : milik sendiri (owned), di heap, bisa diubah
    let literal: &str = "halo";
    let mut s = String::from("Halo");
    s.push(',');
    s.push_str(" Dunia");
    s += "!";
    println!("{s} | literal={literal}");

    // Konversi
    let owned: String = literal.to_string(); // &str -> String
    let pinjam: &str = &owned; // String -> &str
    println!("{owned} {pinjam}");

    // Gabung string
    let a = String::from("Rust");
    let b = String::from("Lang");
    let gabung = format!("{a}-{b}"); // cara paling mudah
    let c2 = a + "&" + &b; // `a` di-move, b dipinjam
    println!("{gabung} {c2}");

    // Method umum
    let teks = "  Belajar Rust Itu Seru  ";
    println!("trim='{}'", teks.trim());
    println!("upper={} lower={}", teks.trim().to_uppercase(), teks.trim().to_lowercase());
    println!("len byte={} jumlah char={}", "héllo".len(), "héllo".chars().count());
    println!("contains Rust? {}", teks.contains("Rust"));
    println!("replace: {}", teks.trim().replace("Seru", "Keren"));
    println!("starts_with: {}", teks.trim().starts_with("Belajar"));
    println!("find: {:?}", teks.find("Rust"));
    let kata: Vec<&str> = teks.split_whitespace().collect();
    println!("split: {:?}", kata);
    println!("join: {}", kata.join("_"));
    let csv = "a,b,c";
    for bagian in csv.split(',') {
        print!("[{bagian}]");
    }
    println!();
    println!("repeat: {}", "ab".repeat(3));
    println!("reverse: {}", "rust".chars().rev().collect::<String>());

    // Index string: TIDAK BISA s[0] karena UTF-8 bisa multi-byte.
    // Pakai chars().nth() atau slicing byte yang valid
    let kota = "Bandung";
    println!("char ke-0: {:?}, slice: {}", kota.chars().nth(0), &kota[0..4]);

    // Iterasi
    for (i, ch) in "abc".char_indices() {
        print!("{i}:{ch} ");
    }
    println!();

    // Raw string & multi-line
    let raw = r"C:\Users\folder\file.txt"; // tanpa escape
    let multi = "baris 1
baris 2";
    println!("{raw}\n{multi}");

    // Format spesifier (cheatsheet)
    let pi = std::f64::consts::PI;
    println!("[{:>8}] [{:<8}] [{:^8}] [{:08.3}] [{:+}] [{:e}]", "kanan", "kiri", "tengah", pi, 5, 1234.5);
    println!("hex={:x} HEX={:X} bin={:b} oct={:o} {:#x}", 255, 255, 5, 8, 255);
}
