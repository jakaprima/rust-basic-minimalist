// ============================================================
// 19. ERROR HANDLING: Option and Result Enumerations
// roadmap: Error Handling
// Jalankan: cargo run --bin 19_option_result
// ============================================================
// Rust TIDAK punya null dan TIDAK punya exception (try/except).
//
// enum Option<T> { Some(T), None }        -> nilai yang mungkin tidak ada
// enum Result<T, E> { Ok(T), Err(E) }     -> operasi yang mungkin gagal
//
// panic!  -> error yang tidak bisa dipulihkan (bug), program berhenti (mirip raise yang tak ditangkap)
// Result  -> error yang bisa ditangani (file tidak ada, input salah, network putus)

use std::num::ParseIntError;

fn cari_index(data: &[i32], target: i32) -> Option<usize> {
    for (i, &x) in data.iter().enumerate() {
        if x == target {
            return Some(i);
        }
    }
    None
}

fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("tidak bisa dibagi nol"))
    } else {
        Ok(a / b)
    }
}

fn parse_umur(s: &str) -> Result<u8, ParseIntError> {
    s.trim().parse::<u8>()
}

fn main() {
    // ================= OPTION =================
    let data = [4, 8, 15, 16, 23, 42];
    // 1. match
    match cari_index(&data, 15) {
        Some(i) => println!("15 ada di index {i}"),
        None => println!("tidak ketemu"),
    }
    // 2. if let
    if let Some(i) = cari_index(&data, 99) {
        println!("ketemu {i}");
    } else {
        println!("99 tidak ketemu");
    }

    // 3. Method-method Option (cheatsheet)
    let ada: Option<i32> = Some(5);
    let kosong: Option<i32> = None;
    println!("is_some={} is_none={}", ada.is_some(), kosong.is_none());
    println!("unwrap_or      : {}", kosong.unwrap_or(0));
    println!("unwrap_or_else : {}", kosong.unwrap_or_else(|| 100 * 2));
    println!("unwrap_or_default: {}", kosong.unwrap_or_default());
    println!("map            : {:?}", ada.map(|x| x * 2));
    println!("and_then       : {:?}", ada.and_then(|x| if x > 3 { Some(x) } else { None }));
    println!("filter         : {:?}", ada.filter(|x| x % 2 == 0));
    println!("or             : {:?}", kosong.or(Some(7)));
    println!("ok_or (->Result): {:?}", kosong.ok_or("nilai kosong"));
    println!("zip            : {:?}", ada.zip(Some('a')));
    // unwrap() / expect() -> PANIC jika None. Pakai hanya jika yakin / di prototipe & test.
    println!("expect         : {}", ada.expect("harusnya ada"));

    // take & replace
    let mut slot = Some(3);
    let diambil = slot.take(); // slot jadi None
    println!("take -> {:?}, slot sekarang {:?}", diambil, slot);

    // ================= RESULT =================
    match bagi(10, 2) {
        Ok(h) => println!("10/2 = {h}"),
        Err(e) => println!("error: {e}"),
    }
    match bagi(1, 0) {
        Ok(h) => println!("hasil {h}"),
        Err(e) => println!("error: {e}"),
    }

    for input in ["25", " 30 ", "abc", "300"] {
        match parse_umur(input) {
            Ok(u) => println!("'{input}' -> umur {u}"),
            Err(e) => println!("'{input}' -> gagal: {e}"),
        }
    }

    // Method-method Result
    let r: Result<i32, String> = Ok(3);
    let e: Result<i32, String> = Err("rusak".into());
    println!("is_ok={} is_err={}", r.is_ok(), e.is_err());
    println!("map={:?} map_err={:?}", r.clone().map(|x| x + 1), e.clone().map_err(|m| m.to_uppercase()));
    println!("unwrap_or={}", e.clone().unwrap_or(-1));
    println!("ok() -> Option: {:?} {:?}", r.clone().ok(), e.clone().ok());
    println!("and_then: {:?}", r.clone().and_then(|x| bagi(x, 0)));

    // Kumpulkan Vec<Result> -> Result<Vec>: berhenti di error pertama
    let semua: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let gagal: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("collect ok={:?} gagal={:?}", semua, gagal.is_err());

    // Ambil yang valid saja (filter_map + ok)
    let valid: Vec<i32> = ["1", "x", "3"].iter().filter_map(|s| s.parse().ok()).collect();
    println!("yang valid: {:?}", valid);

    // ================= PANIC =================
    // panic!("crash!");        -> program berhenti dengan pesan
    // let v = vec![1]; v[10];  -> panic index out of bounds
    // Tangkap panic (jarang dipakai, bukan pengganti try/except):
    let hasil = std::panic::catch_unwind(|| {
        let v: Vec<i32> = Vec::new();
        v[10] // index out of bounds -> panic
    });
    println!("panic tertangkap? {}", hasil.is_err());
    // Set RUST_BACKTRACE=1 untuk melihat stack trace saat panic.
}
