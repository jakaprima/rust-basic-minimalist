// ============================================================
// 05. PATTERN MATCHING & DESTRUCTURING
// roadmap: Language Basics -> Syntax and Semantics
// Jalankan: cargo run --bin 05_pattern_matching_destructuring
// ============================================================
// Mirip `match case` Python 3.10, tapi di Rust match WAJIB exhaustive
// (semua kemungkinan harus ditangani) -> dicek oleh compiler.

#[derive(Debug)]
enum Perintah {
    Keluar,
    Load(String),
    Pindah { x: i32, y: i32 },
    Warna(u8, u8, u8),
}

struct Titik {
    x: i32,
    y: i32,
}

fn http_error(status: u16) -> &'static str {
    match status {
        400 => "Bad request",
        404 => "Not found",
        418 => "I'm a teapot",
        500..=599 => "Server error",
        _ => "Something's wrong",
    }
}

fn proses(cmd: &Perintah) {
    match cmd {
        Perintah::Keluar => println!("Keluar dari program..."),
        Perintah::Load(file) => println!("Meload file: {file}"),
        // destructuring field struct-like enum
        Perintah::Pindah { x: 0, y } => println!("Pindah vertikal ke y={y}"),
        Perintah::Pindah { x, y } => println!("Pindah ke ({x}, {y})"),
        // match guard: `if` tambahan
        Perintah::Warna(r, _, _) if *r > 200 => println!("Warna dominan merah"),
        Perintah::Warna(r, g, b) => println!("Warna rgb({r},{g},{b})"),
    }
}

fn proses_command(command: &[&str]) {
    // slice pattern (mirip match list di Python)
    match command {
        ["quit"] => println!("Keluar..."),
        ["load", filename] => println!("Load {filename}"),
        ["user", name, "admin"] => println!("User {name} adalah admin"),
        ["user", name, role] => println!("User {name} role {role}"),
        [pertama, .., terakhir] => println!("Tidak dikenal: {pertama} ... {terakhir}"),
        _ => println!("Perintah kosong / tidak dikenal"),
    }
}

fn main() {
    println!("{}", http_error(404));
    println!("{}", http_error(503));

    let daftar = vec![
        Perintah::Keluar,
        Perintah::Load("data.txt".to_string()),
        Perintah::Pindah { x: 0, y: 5 },
        Perintah::Pindah { x: 3, y: 4 },
        Perintah::Warna(255, 0, 0),
        Perintah::Warna(10, 20, 30),
    ];
    for c in &daftar {
        proses(c);
    }

    proses_command(&["load", "data.txt"]);
    proses_command(&["user", "Jaka", "admin"]);
    proses_command(&["user", "Budi", "guest"]);
    proses_command(&["hapus", "semua", "sekarang"]);
    proses_command(&[]);

    // ---------- DESTRUCTURING ----------
    // Tuple
    let (a, b, _) = (1, "dua", 3.0); // `_` = abaikan
    println!("{a} {b}");

    // Struct
    let t = Titik { x: 7, y: -2 };
    let Titik { x, y } = t;
    println!("x={x} y={y}");

    // Nested + rename
    let ((p, q), Titik { x: tx, .. }) = ((1, 2), Titik { x: 9, y: 0 });
    println!("p={p} q={q} tx={tx}");

    // Array / slice
    let arr = [10, 20, 30, 40, 50];
    let [first, second, rest @ ..] = arr;
    println!("{first} {second} {:?}", rest);

    // Binding dengan @
    let umur = 17;
    match umur {
        n @ 0..=12 => println!("anak-anak ({n})"),
        n @ 13..=19 => println!("remaja ({n})"),
        n => println!("dewasa ({n})"),
    }

    // ---------- IF LET & LET ELSE ----------
    // if let: kalau hanya peduli 1 pola
    let mungkin: Option<i32> = Some(42);
    if let Some(v) = mungkin {
        println!("ada nilai {v}");
    }

    // let-else: ambil nilai atau keluar (return/break/panic)
    let teks = "123";
    let Ok(angka) = teks.parse::<i32>() else {
        println!("bukan angka");
        return;
    };
    println!("angka = {angka}");

    // matches! macro -> menghasilkan bool
    let c = 'k';
    println!("huruf kecil? {}", matches!(c, 'a'..='z'));

    // Destructuring di parameter function & for loop
    let pasangan = vec![("a", 1), ("b", 2)];
    for (huruf, nomor) in pasangan {
        println!("{huruf} -> {nomor}");
    }
}
