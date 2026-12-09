// TANTANGAN 05: Game tebak angka (input user, loop, match, Ordering) — program interaktif
// Jalankan: cargo run --example tantangan_05_tebak_angka
//
// SOAL:
// - Komputer memilih angka acak 1..=100 (tanpa crate rand: pakai waktu sistem sebagai seed).
// - User menebak lewat stdin. Beri petunjuk "terlalu kecil" / "terlalu besar".
// - Input bukan angka -> beri pesan, jangan crash.
// - Ketik "q" untuk menyerah. Tampilkan jumlah percobaan saat menang.

use std::cmp::Ordering;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

fn angka_acak(min: u32, max: u32) -> u32 {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    min + nanos % (max - min + 1)
}

fn main() {
    let rahasia = angka_acak(1, 100);
    let mut percobaan = 0;
    println!("Tebak angka 1 sampai 100! (ketik q untuk menyerah)");

    loop {
        print!("Tebakanmu: ");
        io::stdout().flush().unwrap(); // print! tidak otomatis flush

        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap_or(0) == 0 {
            println!("\ninput habis, keluar.");
            break;
        }
        let input = input.trim();
        if input.eq_ignore_ascii_case("q") {
            println!("Menyerah? Jawabannya {rahasia}.");
            break;
        }

        let tebakan: u32 = match input.parse() {
            Ok(n) => n,
            Err(_) => {
                println!("'{input}' bukan angka, coba lagi.");
                continue;
            }
        };
        percobaan += 1;

        match tebakan.cmp(&rahasia) {
            Ordering::Less => println!("Terlalu kecil!"),
            Ordering::Greater => println!("Terlalu besar!"),
            Ordering::Equal => {
                println!("Benar! Angkanya {rahasia}. Kamu menebak dalam {percobaan} percobaan.");
                break;
            }
        }
    }
}
