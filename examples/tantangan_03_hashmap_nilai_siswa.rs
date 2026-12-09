// TANTANGAN 03: Vec, HashMap, BTreeMap & struct (materi 07, 11, 16)
// Jalankan: cargo run --example tantangan_03_hashmap_nilai_siswa
//
// SOAL: Diberikan data CSV nilai siswa (nama,mapel,nilai).
// 1. Parse menjadi Vec<Nilai>. Baris rusak dilewati (laporkan).
// 2. Hitung rata-rata nilai per siswa (urut nama).
// 3. Cari siswa dengan rata-rata tertinggi.
// 4. Kelompokkan nama siswa per mapel yang nilainya >= 80.

use std::collections::{BTreeMap, HashMap};

const DATA: &str = "\
ani,matematika,90
ani,fisika,85
budi,matematika,70
budi,fisika,seratus
caca,matematika,88
caca,fisika,95
budi,kimia,82
baris rusak";

#[derive(Debug)]
struct Nilai<'a> {
    nama: &'a str,
    mapel: &'a str,
    nilai: u32,
}

fn parse(data: &str) -> (Vec<Nilai<'_>>, Vec<String>) {
    let mut ok = Vec::new();
    let mut gagal = Vec::new();
    for (no, baris) in data.lines().enumerate() {
        let kolom: Vec<&str> = baris.split(',').map(str::trim).collect();
        match kolom.as_slice() {
            [nama, mapel, nilai] => match nilai.parse() {
                // nama & mapel bertipe &&str (pinjam dari slice) -> * untuk jadi &str
                Ok(n) => ok.push(Nilai { nama: *nama, mapel: *mapel, nilai: n }),
                Err(e) => gagal.push(format!("baris {}: nilai '{nilai}' tidak valid ({e})", no + 1)),
            },
            _ => gagal.push(format!("baris {}: format salah '{baris}'", no + 1)),
        }
    }
    (ok, gagal)
}

fn main() {
    let (data, error) = parse(DATA);
    for e in &error {
        println!("[skip] {e}");
    }

    // 2. rata-rata per siswa (BTreeMap -> otomatis urut nama)
    let mut per_siswa: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for n in &data {
        per_siswa.entry(n.nama).or_default().push(n.nilai);
    }
    let rata: BTreeMap<&str, f64> = per_siswa
        .iter()
        .map(|(nama, v)| (*nama, v.iter().sum::<u32>() as f64 / v.len() as f64))
        .collect();
    for (nama, r) in &rata {
        println!("{nama:<6} rata-rata {r:.2}");
    }

    // 3. tertinggi (f64 tidak Ord -> pakai max_by + partial_cmp / total_cmp)
    if let Some((nama, r)) = rata.iter().max_by(|a, b| a.1.total_cmp(b.1)) {
        println!("Juara: {nama} ({r:.2})");
    }

    // 4. per mapel nilai >= 80
    let mut bagus: HashMap<&str, Vec<&str>> = HashMap::new();
    for n in data.iter().filter(|n| n.nilai >= 80) {
        bagus.entry(n.mapel).or_default().push(n.nama);
    }
    let mut mapel: Vec<_> = bagus.into_iter().collect();
    mapel.sort();
    for (m, siswa) in mapel {
        println!("{m}: {:?}", siswa);
    }
}
