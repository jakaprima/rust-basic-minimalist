// ============================================================
// 20. PROPAGATING ERRORS AND THE `?` OPERATOR
// roadmap: Error Handling
// Jalankan: cargo run --bin 20_error_propagation_question_mark
// ============================================================
// Operator `?` di belakang Result/Option:
//   - Ok(v) / Some(v) -> ambil v, lanjut
//   - Err(e) / None   -> RETURN lebih awal dari function, kirim error ke pemanggil
// Error otomatis dikonversi lewat trait From (misal io::Error -> Box<dyn Error>).
// `?` hanya bisa dipakai di function yang return-nya Result / Option.

use std::error::Error;
use std::fs;
use std::io::{self, Read};

// Versi panjang (tanpa ?) -> verbose
fn baca_file_manual(path: &str) -> Result<String, io::Error> {
    let file = fs::File::open(path);
    let mut file = match file {
        Ok(f) => f,
        Err(e) => return Err(e),
    };
    let mut isi = String::new();
    match file.read_to_string(&mut isi) {
        Ok(_) => Ok(isi),
        Err(e) => Err(e),
    }
}

// Versi dengan ? -> ringkas
fn baca_file(path: &str) -> Result<String, io::Error> {
    let mut isi = String::new();
    fs::File::open(path)?.read_to_string(&mut isi)?;
    Ok(isi)
}

// Paling ringkas: pakai helper std
fn baca_file_singkat(path: &str) -> io::Result<String> {
    fs::read_to_string(path)
}

// Error berbeda jenis (io::Error & ParseIntError) -> Box<dyn Error> menampung semuanya
fn jumlah_angka_di_file(path: &str) -> Result<i64, Box<dyn Error>> {
    let isi = fs::read_to_string(path)?; // io::Error -> Box<dyn Error>
    let mut total = 0;
    for baris in isi.lines() {
        let baris = baris.trim();
        if baris.is_empty() {
            continue;
        }
        total += baris.parse::<i64>()?; // ParseIntError -> Box<dyn Error>
    }
    Ok(total)
}

// `?` juga berlaku untuk Option
fn huruf_pertama_kata_kedua(kalimat: &str) -> Option<char> {
    let kata = kalimat.split_whitespace().nth(1)?;
    kata.chars().next()
}

// Tambah konteks ke error dengan map_err
fn baca_config(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("gagal baca config '{path}': {e}"))
}

// main juga boleh mengembalikan Result -> `?` bisa dipakai di main
fn main() -> Result<(), Box<dyn Error>> {
    // siapkan file contoh di folder temp
    let dir = std::env::temp_dir();
    let path_ok = dir.join("rust_belajar_angka.txt");
    let path_rusak = dir.join("rust_belajar_rusak.txt");
    fs::write(&path_ok, "10\n20\n\n30\n")?;
    fs::write(&path_rusak, "10\nsepuluh\n")?;
    let p_ok = path_ok.to_str().unwrap();
    let p_rusak = path_rusak.to_str().unwrap();

    println!("manual : {:?}", baca_file_manual(p_ok).map(|s| s.len()));
    println!("dengan ?: {:?}", baca_file(p_ok).map(|s| s.lines().count()));
    println!("singkat: {:?}", baca_file_singkat("tidak_ada.txt").is_err());

    match jumlah_angka_di_file(p_ok) {
        Ok(t) => println!("total = {t}"),
        Err(e) => println!("error: {e}"),
    }
    match jumlah_angka_di_file(p_rusak) {
        Ok(t) => println!("total = {t}"),
        Err(e) => println!("error: {e}"),
    }
    match jumlah_angka_di_file("tidak_ada.txt") {
        Ok(t) => println!("total = {t}"),
        Err(e) => println!("error: {e}"),
    }

    println!("{:?}", huruf_pertama_kata_kedua("belajar rust"));
    println!("{:?}", huruf_pertama_kata_kedua("satu"));
    println!("{:?}", baca_config("config.toml"));

    // Bersihkan
    fs::remove_file(&path_ok)?;
    fs::remove_file(&path_rusak)?;

    // Jika main return Err, program keluar dengan exit code 1 dan mencetak error (Debug).
    Ok(())
}
