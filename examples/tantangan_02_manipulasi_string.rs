// TANTANGAN 02: Manipulasi string & searching (materi 10, 14)
// Jalankan: cargo run --example tantangan_02_manipulasi_string
//
// SOAL:
// 1. is_palindrom("Kasur ini rusak") -> true (abaikan spasi & huruf besar/kecil)
// 2. hitung_vokal("Belajar Rust") -> 4
// 3. balik_tiap_kata("halo dunia rust") -> "olah ainud tsur"
// 4. title_case("belajar bahasa rust") -> "Belajar Bahasa Rust"
// 5. cari_semua("abrakadabra", "abra") -> [0, 7]  (posisi kemunculan)
// 6. kompres("aaabccdddd") -> "a3b1c2d4"

fn is_palindrom(s: &str) -> bool {
    let bersih: Vec<char> = s.chars().filter(|c| c.is_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    bersih.iter().eq(bersih.iter().rev())
}

fn hitung_vokal(s: &str) -> usize {
    s.chars().filter(|c| "aiueoAIUEO".contains(*c)).count()
}

fn balik_tiap_kata(s: &str) -> String {
    s.split_whitespace().map(|w| w.chars().rev().collect::<String>()).collect::<Vec<_>>().join(" ")
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(pertama) => pertama.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn cari_semua(teks: &str, pola: &str) -> Vec<usize> {
    teks.match_indices(pola).map(|(i, _)| i).collect()
}

fn kompres(s: &str) -> String {
    let mut hasil = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let mut n = 1;
        while chars.peek() == Some(&c) {
            chars.next();
            n += 1;
        }
        hasil.push_str(&format!("{c}{n}"));
    }
    hasil
}

fn main() {
    println!("{}", is_palindrom("Kasur ini rusak"));
    println!("{}", hitung_vokal("Belajar Rust"));
    println!("{}", balik_tiap_kata("halo dunia rust"));
    println!("{}", title_case("belajar bahasa rust"));
    println!("{:?}", cari_semua("abrakadabra", "abra"));
    println!("{}", kompres("aaabccdddd"));

    assert!(is_palindrom("Kasur ini rusak"));
    assert!(!is_palindrom("rust"));
    assert_eq!(hitung_vokal("Belajar Rust"), 4);
    assert_eq!(title_case("belajar bahasa rust"), "Belajar Bahasa Rust");
    assert_eq!(cari_semua("abrakadabra", "abra"), vec![0, 7]);
    assert_eq!(kompres("aaabccdddd"), "a3b1c2d4");
    println!("Semua jawaban benar ✔");
}
