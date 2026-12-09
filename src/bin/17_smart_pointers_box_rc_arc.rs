// ============================================================
// 17. ADVANCED: SMART POINTERS -> Box, Rc, Arc (+ RefCell, Weak)
// roadmap: Language Basics -> Advanced Topics
// Jalankan: cargo run --bin 17_smart_pointers_box_rc_arc
// ============================================================
//
// CHEATSHEET
// Box<T>        : 1 owner, data di heap. Untuk tipe rekursif, trait object, data besar.
// Rc<T>         : Reference Counted, BANYAK owner, single-thread saja, read-only.
// Arc<T>        : Atomic Rc, banyak owner, AMAN lintas thread.
// RefCell<T>    : "interior mutability" -> ubah data walau dipegang lewat & (dicek saat RUNTIME).
// Rc<RefCell<T>>: banyak owner + bisa diubah (single-thread)
// Arc<Mutex<T>> : banyak owner + bisa diubah (multi-thread) -> lihat file 18
// Weak<T>       : reference yang tidak menambah count -> cegah reference cycle (memory leak)

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::thread;

// Tipe rekursif butuh Box
#[derive(Debug)]
enum Tree {
    Leaf(i32),
    Node(Box<Tree>, Box<Tree>),
}

fn jumlah_tree(t: &Tree) -> i32 {
    match t {
        Tree::Leaf(v) => *v,
        Tree::Node(l, r) => jumlah_tree(l) + jumlah_tree(r),
    }
}

// Parent-child dengan Rc + Weak
#[derive(Debug)]
struct Folder {
    nama: String,
    parent: RefCell<Weak<Folder>>,
    anak: RefCell<Vec<Rc<Folder>>>,
}

fn main() {
    // ---------- BOX ----------
    let b = Box::new(5);
    println!("box = {}, dereference *b + 1 = {}", b, *b + 1);
    let t = Tree::Node(Box::new(Tree::Leaf(1)), Box::new(Tree::Node(Box::new(Tree::Leaf(2)), Box::new(Tree::Leaf(3)))));
    println!("jumlah tree = {}", jumlah_tree(&t));

    // Box<dyn Trait> untuk koleksi tipe berbeda
    let fungsi: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|x: i32| x + 1), Box::new(|x: i32| x * 10)];
    for f in &fungsi {
        print!("{} ", f(5));
    }
    println!();

    // ---------- RC ----------
    let data = Rc::new(String::from("data bersama"));
    println!("count awal = {}", Rc::strong_count(&data));
    let a = Rc::clone(&data); // clone Rc = tambah counter, BUKAN copy data
    {
        let b = Rc::clone(&data);
        println!("count = {} ({}, {})", Rc::strong_count(&data), a, b);
    }
    println!("count setelah b drop = {}", Rc::strong_count(&data));

    // ---------- RefCell (interior mutability) ----------
    let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
    let pemilik_lain = Rc::clone(&shared);
    pemilik_lain.borrow_mut().push(4); // borrow_mut() -> RefMut
    println!("isi shared = {:?}", shared.borrow()); // borrow() -> Ref
    // Kalau melanggar aturan borrow saat runtime (borrow_mut 2x bersamaan) -> PANIC.
    // try_borrow_mut() untuk versi yang mengembalikan Result.

    // ---------- WEAK ----------
    let root = Rc::new(Folder {
        nama: "root".into(),
        parent: RefCell::new(Weak::new()),
        anak: RefCell::new(vec![]),
    });
    let docs = Rc::new(Folder {
        nama: "docs".into(),
        parent: RefCell::new(Weak::new()),
        anak: RefCell::new(vec![]),
    });
    *docs.parent.borrow_mut() = Rc::downgrade(&root); // Weak ke parent
    root.anak.borrow_mut().push(Rc::clone(&docs)); // Rc (strong) ke anak
    let nama_parent = docs.parent.borrow().upgrade().map(|p| p.nama.clone());
    println!("parent dari {} = {:?}", docs.nama, nama_parent);
    println!("root: strong={} weak={}", Rc::strong_count(&root), Rc::weak_count(&root));
    println!("jumlah anak root = {}", root.anak.borrow().len());

    // ---------- ARC (multi-thread) ----------
    // Rc tidak bisa dikirim ke thread lain (bukan Send). Pakai Arc.
    let config = Arc::new(vec!["db=postgres", "port=5432"]);
    let mut handles = vec![];
    for i in 0..3 {
        let cfg = Arc::clone(&config);
        handles.push(thread::spawn(move || {
            println!("thread {i} baca config {:?}", cfg);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("Arc strong count akhir = {}", Arc::strong_count(&config));
}
