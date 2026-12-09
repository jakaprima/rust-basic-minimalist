// ============================================================
// 11. DATA STRUCTURES (2): Vector, HashMap, HashSet
// roadmap: Language Basics -> Data Structures
// Jalankan: cargo run --bin 11_vector_hashmap_hashset
// ============================================================
// Padanan Python:  list -> Vec<T> | dict -> HashMap<K,V> | set -> HashSet<T>

use std::collections::{HashMap, HashSet};

fn main() {
    // ================= VEC (list dinamis, di heap) =================
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    let mut v2 = vec![10, 20, 30]; // macro vec!
    println!("v={:?} v2={:?}", v, v2);

    // Akses
    println!("v[0]={} first={:?} last={:?} get(9)={:?}", v[0], v.first(), v.last(), v.get(9));

    // Ubah
    v2[1] = 25;
    v2.insert(0, 5); // insert di index
    let dihapus = v2.remove(1); // hapus index -> kembalikan nilai
    let terakhir = v2.pop(); // Option<T>
    println!("v2={:?} dihapus={} pop={:?}", v2, dihapus, terakhir);
    v.extend([7, 8, 9]); // seperti list.extend
    v.sort(); // sort ascending
    v.reverse();
    v.dedup(); // hapus duplikat berurutan
    v.retain(|&x| x != 8); // filter in-place
    println!("v={:?} len={} kosong? {}", v, v.len(), v.is_empty());

    // Sorting custom
    let mut nama = vec!["budi", "Ani", "caca"];
    nama.sort_by_key(|s| s.to_lowercase());
    println!("sort case-insensitive: {:?}", nama);
    let mut angka = vec![5, 1, 4];
    angka.sort_by(|a, b| b.cmp(a)); // descending
    println!("descending: {:?}", angka);

    // Iterasi
    for x in &v {
        print!("{x} "); // pinjam read-only
    }
    println!();
    for x in v.iter_mut() {
        *x *= 10; // ubah lewat referensi mutable
    }
    println!("dikali 10: {:?}", v);

    // "List comprehension" versi Rust = iterator chain
    let genap_kuadrat: Vec<i32> = (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).collect();
    println!("genap kuadrat: {:?}", genap_kuadrat);
    let total: i32 = genap_kuadrat.iter().sum();
    let maks = genap_kuadrat.iter().max();
    println!("total={total} maks={:?}", maks);
    println!("any>50? {} all genap? {}", genap_kuadrat.iter().any(|&x| x > 50), genap_kuadrat.iter().all(|x| x % 2 == 0));
    println!("posisi 36: {:?}", genap_kuadrat.iter().position(|&x| x == 36));
    // zip, chunks, windows
    let a = [1, 2, 3];
    let b = ["satu", "dua", "tiga"];
    let pasangan: Vec<(i32, &str)> = a.iter().copied().zip(b.iter().copied()).collect();
    println!("zip: {:?}", pasangan);
    println!("chunks(2): {:?}", [1, 2, 3, 4, 5].chunks(2).collect::<Vec<_>>());
    println!("windows(2): {:?}", [1, 2, 3, 4].windows(2).collect::<Vec<_>>());

    // ================= HASHMAP (dict) =================
    let mut skor: HashMap<String, i32> = HashMap::new();
    skor.insert("Ani".to_string(), 90);
    skor.insert("Budi".to_string(), 75);
    skor.insert("Ani".to_string(), 95); // overwrite

    // Akses aman
    match skor.get("Ani") {
        Some(s) => println!("skor Ani = {s}"),
        None => println!("tidak ada"),
    }
    println!("ada Caca? {}", skor.contains_key("Caca"));
    println!("Caca (default 0): {}", skor.get("Caca").copied().unwrap_or(0));

    // entry API: insert kalau belum ada
    skor.entry("Caca".to_string()).or_insert(60);
    *skor.entry("Budi".to_string()).or_insert(0) += 5;

    // Iterasi (urutan TIDAK dijamin, pakai BTreeMap kalau butuh urut)
    for (nama, nilai) in &skor {
        println!("{nama}: {nilai}");
    }
    skor.remove("Budi");
    println!("keys={:?}", skor.keys().collect::<Vec<_>>());
    println!("values={:?}", skor.values().collect::<Vec<_>>());

    // Contoh klasik: hitung frekuensi kata
    let teks = "rust itu cepat dan rust itu aman";
    let mut frek: HashMap<&str, usize> = HashMap::new();
    for kata in teks.split_whitespace() {
        *frek.entry(kata).or_insert(0) += 1;
    }
    println!("frekuensi: {:?}", frek);

    // Dari Vec of tuple ke HashMap
    let kota: HashMap<&str, &str> = vec![("BDG", "Bandung"), ("JKT", "Jakarta")].into_iter().collect();
    println!("{:?}", kota.get("BDG"));

    // ================= HASHSET (set) =================
    let mut s1: HashSet<i32> = [1, 2, 3, 4].into_iter().collect();
    let s2: HashSet<i32> = HashSet::from([3, 4, 5]);
    s1.insert(2); // duplikat diabaikan
    println!("insert baru? {}", s1.insert(10));
    println!("contains 3? {}", s1.contains(&3));

    let mut irisan: Vec<_> = s1.intersection(&s2).collect();
    let mut gabungan: Vec<_> = s1.union(&s2).collect();
    let mut selisih: Vec<_> = s1.difference(&s2).collect();
    let mut sym: Vec<_> = s1.symmetric_difference(&s2).collect();
    irisan.sort();
    gabungan.sort();
    selisih.sort();
    sym.sort();
    println!("intersection={:?} union={:?} difference={:?} symmetric={:?}", irisan, gabungan, selisih, sym);

    // Menghapus duplikat dari Vec
    let dup = vec![1, 1, 2, 3, 3, 3];
    let unik: HashSet<_> = dup.into_iter().collect();
    println!("unik: {} elemen", unik.len());
}
