// TANTANGAN 01: FizzBuzz & operator (materi 02-03)
// Jalankan: cargo run --example tantangan_01_fizzbuzz
//
// SOAL:
// 1. Cetak angka 1..=30. Kelipatan 3 -> "Fizz", kelipatan 5 -> "Buzz", keduanya -> "FizzBuzz".
// 2. Buat versi dengan `match` pada tuple (n % 3, n % 5).
// 3. Hitung berapa banyak "Fizz", "Buzz", "FizzBuzz" yang muncul.
// Coba kerjakan sendiri dulu sebelum melihat jawaban di bawah!

fn fizzbuzz_if(n: u32) -> String {
    if n % 15 == 0 {
        "FizzBuzz".to_string()
    } else if n % 3 == 0 {
        "Fizz".to_string()
    } else if n % 5 == 0 {
        "Buzz".to_string()
    } else {
        n.to_string()
    }
}

fn fizzbuzz_match(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".into(),
        (0, _) => "Fizz".into(),
        (_, 0) => "Buzz".into(),
        _ => n.to_string(),
    }
}

fn main() {
    let hasil: Vec<String> = (1..=30).map(fizzbuzz_if).collect();
    println!("{}", hasil.join(" "));

    // pastikan kedua versi sama
    assert!((1..=100).all(|n| fizzbuzz_if(n) == fizzbuzz_match(n)));

    let (mut f, mut b, mut fb) = (0, 0, 0);
    for s in &hasil {
        match s.as_str() {
            "Fizz" => f += 1,
            "Buzz" => b += 1,
            "FizzBuzz" => fb += 1,
            _ => {}
        }
    }
    println!("Fizz={f} Buzz={b} FizzBuzz={fb}");
}
