// ============================================================
// 16. ADVANCED: BTreeMap & BTreeSet
// roadmap: Language Basics -> Advanced Topics
// Jalankan: cargo run --bin 16_btreemap_btreeset
// ============================================================
// HashMap/HashSet : O(1) rata-rata, urutan ACAK
// BTreeMap/BTreeSet: O(log n), urutan TERURUT berdasarkan key, mendukung range query
// Pakai BTree kalau butuh: output terurut, min/max key, atau range.

use std::collections::{BTreeMap, BTreeSet};

fn main() {
    // ---------- BTreeMap ----------
    let mut nilai: BTreeMap<&str, u32> = BTreeMap::new();
    nilai.insert("dina", 88);
    nilai.insert("ani", 92);
    nilai.insert("caca", 75);
    nilai.insert("budi", 81);

    // Iterasi selalu urut berdasarkan key
    for (nama, n) in &nilai {
        println!("{nama}: {n}");
    }

    println!("key pertama={:?} terakhir={:?}", nilai.first_key_value(), nilai.last_key_value());

    // Range query: semua nama dari "b" sampai sebelum "d"
    for (nama, n) in nilai.range("b".."d") {
        println!("range b..d -> {nama}: {n}");
    }

    // entry API sama seperti HashMap
    *nilai.entry("ani").or_insert(0) += 1;
    println!("ani sekarang {}", nilai["ani"]);

    // Contoh: histogram terurut
    let data = [3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5];
    let mut hist: BTreeMap<i32, usize> = BTreeMap::new();
    for x in data {
        *hist.entry(x).or_default() += 1;
    }
    for (k, c) in &hist {
        println!("{k}: {}", "*".repeat(*c));
    }

    // ---------- BTreeSet ----------
    let mut set: BTreeSet<i32> = [50, 10, 40, 20, 30].into_iter().collect();
    set.insert(25);
    println!("set terurut: {:?}", set);
    println!("min={:?} max={:?}", set.first(), set.last());
    println!(">= 25: {:?}", set.range(25..).collect::<Vec<_>>());
    let pertama = set.pop_first();
    println!("pop_first={:?} sisa={:?}", pertama, set);

    let a: BTreeSet<char> = "hello".chars().collect();
    let b: BTreeSet<char> = "world".chars().collect();
    println!("huruf sama: {:?}", a.intersection(&b).collect::<String>());
}
