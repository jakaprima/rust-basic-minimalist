// ============================================================
// 12. DATA STRUCTURES (3): LinkedList, Stack, Queue, Binary Heap
// roadmap: Language Basics -> Data Structures
// Jalankan: cargo run --bin 12_linkedlist_stack_queue_heap
// ============================================================
// Semua ada di std::collections:
// Vec        -> Stack (LIFO)
// VecDeque   -> Queue / Deque (FIFO, ring buffer)
// LinkedList -> doubly linked list (jarang dipakai, Vec/VecDeque biasanya lebih cepat)
// BinaryHeap -> priority queue (max-heap)

use std::cmp::Reverse;
use std::collections::{BinaryHeap, LinkedList, VecDeque};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Tugas {
    prioritas: u8, // field pertama dipakai duluan oleh derive(Ord)
    nama: String,
}

fn main() {
    // ---------- STACK (LIFO) pakai Vec ----------
    let mut stack = Vec::new();
    stack.push("a");
    stack.push("b");
    stack.push("c");
    println!("peek={:?}", stack.last());
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!("<- urutan pop stack");

    // Contoh: cek kurung seimbang
    println!("'(a[b]{{c}})' seimbang? {}", kurung_seimbang("(a[b]{c})"));
    println!("'(]' seimbang? {}", kurung_seimbang("(]"));

    // ---------- QUEUE (FIFO) pakai VecDeque ----------
    let mut antrian: VecDeque<&str> = VecDeque::new();
    antrian.push_back("pelanggan 1");
    antrian.push_back("pelanggan 2");
    antrian.push_front("VIP"); // deque: bisa dari depan
    println!("front={:?} back={:?}", antrian.front(), antrian.back());
    while let Some(p) = antrian.pop_front() {
        println!("melayani {p}");
    }

    // ---------- LINKED LIST ----------
    let mut ll: LinkedList<i32> = LinkedList::new();
    ll.push_back(2);
    ll.push_back(3);
    ll.push_front(1);
    println!("linked list: {:?} len={}", ll, ll.len());
    ll.pop_front();
    println!("setelah pop_front: {:?}", ll);

    // Membuat singly linked list sendiri (latihan ownership + Box)
    let list = Node::new(1, Some(Box::new(Node::new(2, Some(Box::new(Node::new(3, None)))))));
    list.cetak();

    // ---------- BINARY HEAP (priority queue) ----------
    let mut heap = BinaryHeap::new();
    heap.push(5);
    heap.push(1);
    heap.push(8);
    heap.push(3);
    println!("peek (max)={:?}", heap.peek());
    print!("pop max-heap: ");
    while let Some(x) = heap.pop() {
        print!("{x} ");
    }
    println!();

    // Min-heap -> bungkus dengan Reverse
    let mut min_heap = BinaryHeap::new();
    for x in [5, 1, 8, 3] {
        min_heap.push(Reverse(x));
    }
    print!("pop min-heap: ");
    while let Some(Reverse(x)) = min_heap.pop() {
        print!("{x} ");
    }
    println!();

    // Heap dengan struct (butuh Ord)
    let mut tugas = BinaryHeap::new();
    tugas.push(Tugas { prioritas: 2, nama: "cuci piring".into() });
    tugas.push(Tugas { prioritas: 9, nama: "deploy hotfix".into() });
    tugas.push(Tugas { prioritas: 5, nama: "review PR".into() });
    while let Some(t) = tugas.pop() {
        println!("[{}] {}", t.prioritas, t.nama);
    }
}

fn kurung_seimbang(s: &str) -> bool {
    let mut st = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => st.push(c),
            ')' => {
                if st.pop() != Some('(') {
                    return false;
                }
            }
            ']' => {
                if st.pop() != Some('[') {
                    return false;
                }
            }
            '}' => {
                if st.pop() != Some('{') {
                    return false;
                }
            }
            _ => {}
        }
    }
    st.is_empty()
}

// Singly linked list sederhana
struct Node {
    nilai: i32,
    next: Option<Box<Node>>,
}

impl Node {
    fn new(nilai: i32, next: Option<Box<Node>>) -> Self {
        Node { nilai, next }
    }
    fn cetak(&self) {
        let mut cur = Some(self);
        while let Some(n) = cur {
            print!("{} -> ", n.nilai);
            cur = n.next.as_deref(); // Option<Box<Node>> -> Option<&Node>
        }
        println!("None");
    }
}
