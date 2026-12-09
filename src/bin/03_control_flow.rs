// ============================================================
// 03. CONTROL FLOW AND CONSTRUCTS
// roadmap: Language Basics -> Syntax and Semantics
// Jalankan: cargo run --bin 03_control_flow
// ============================================================
//
// Di Rust hampir semua adalah EXPRESSION (menghasilkan nilai), termasuk if, match, loop, block {}.
// Baris TANPA titik koma di akhir block = nilai kembalian block tersebut.

fn main() {
    // ---------- IF / ELSE IF / ELSE ----------
    let nilai = 78;
    if nilai >= 85 {
        println!("A");
    } else if nilai >= 70 {
        println!("B");
    } else {
        println!("C");
    }
    // Kondisi HARUS bool. `if 1 { }` -> error (tidak seperti Python yang truthy/falsy)

    // if sebagai expression (pengganti ternary operator)
    let status = if nilai >= 75 { "lulus" } else { "remedial" };
    println!("status: {status}");

    // ---------- BLOCK EXPRESSION ----------
    let hasil = {
        let a = 3;
        let b = 4;
        a * b // tanpa ; -> jadi nilai block
    };
    println!("hasil block = {hasil}");

    // ---------- LOOP (infinite) ----------
    let mut counter = 0;
    let hasil_loop = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // loop bisa mengembalikan nilai lewat break
        }
    };
    println!("hasil loop = {hasil_loop}");

    // Loop label untuk break dari nested loop
    'luar: for i in 0..5 {
        for j in 0..5 {
            if i * j == 6 {
                println!("ketemu i={i} j={j}");
                break 'luar;
            }
        }
    }

    // ---------- WHILE ----------
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("Meluncur!");

    // ---------- FOR + RANGE ----------
    for i in 0..3 {
        // 0,1,2  (exclusive)
        print!("{i} ");
    }
    for i in 0..=3 {
        // 0,1,2,3 (inclusive)
        print!("{i} ");
    }
    for i in (1..4).rev() {
        // mundur 3,2,1
        print!("{i} ");
    }
    for i in (0..10).step_by(3) {
        // 0,3,6,9
        print!("{i} ");
    }
    println!();

    // FOR atas koleksi
    let buah = ["apel", "jeruk", "mangga"];
    for b in buah.iter() {
        println!("buah: {b}");
    }
    // dengan index (seperti enumerate() di Python)
    for (idx, b) in buah.iter().enumerate() {
        println!("{idx}: {b}");
    }

    // continue
    for i in 1..=10 {
        if i % 2 == 0 {
            continue;
        }
        print!("{i} ");
    }
    println!();

    // ---------- WHILE LET ----------
    let mut tumpukan = vec![1, 2, 3];
    while let Some(top) = tumpukan.pop() {
        println!("pop: {top}");
    }

    // ---------- MATCH (switch case versi kuat) ----------
    let angka = 7;
    match angka {
        1 => println!("satu"),
        2 | 3 => println!("dua atau tiga"),
        4..=9 => println!("antara 4 sampai 9"),
        _ => println!("lainnya"), // `_` = default, match WAJIB exhaustive
    }
    // Detail pattern matching ada di 05_pattern_matching_destructuring.rs

    // ---------- OPERATOR ----------
    // Aritmatika : + - * / %      (int / int = int, 7/2 = 3)
    // Perbandingan: == != < > <= >=
    // Logika     : && || !
    // Bitwise    : & | ^ << >>
    // Tidak ada ++ atau --  -> pakai += 1
    println!("7/2={} 7%2={} 7.0/2.0={}", 7 / 2, 7 % 2, 7.0 / 2.0);
    println!("pangkat: {} {}", 2_i32.pow(10), 2.0_f64.powf(0.5));
}
