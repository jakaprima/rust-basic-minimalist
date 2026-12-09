# Rust Basic Minimalist

Catatan, cheatsheet, dan contoh kode belajar **Rust** dalam Bahasa Indonesia.
Urutan materi mengikuti **[roadmap.sh/rust](https://roadmap.sh/rust)**.
Semua contoh hanya memakai standard library (tanpa dependency), jadi bisa langsung dijalankan.

---

## Setup

### Install Rust (Windows)
1. Install **Visual Studio C++ Build Tools** (linker MSVC). Installer rustup akan menawarkannya.
2. Install rustup: unduh `rustup-init.exe` dari <https://rustup.rs>, atau
   ```powershell
   winget install Rustlang.Rustup
   ```
3. Buka terminal baru, lalu cek:
   ```powershell
   rustc --version
   cargo --version
   ```
4. Editor: VS Code + extension **rust-analyzer** (debugger: **CodeLLDB**), atau RustRover.

### Menjalankan materi
```powershell
cargo run --bin 01_intro_hello_world        # 1 materi (file di src/bin/)
cargo run --example tantangan_01_fizzbuzz   # tantangan/latihan (file di examples/)
cargo test                                  # semua test (unit, integration, doc test)
cargo test --bin 24_unit_integration_testing
cargo doc --open                            # dokumentasi library (src/lib.rs)
cargo run --release --bin 40_debugging_profiling
```

> Analogi dengan versi Python: `python 3string.py` menjadi `cargo run --bin 10_primitive_types_string_array`.

---

## Struktur

```text
rust-basic-minimalist/
├── Cargo.toml
├── src/
│   ├── lib.rs              # library crate (dipakai materi 22, 24, 39)
│   ├── matematika.rs       # module file + unit test + doc test
│   ├── geometri/           # module folder (mod.rs + bentuk.rs)
│   └── bin/                # 1 file = 1 materi, urut roadmap
├── tests/
│   └── integration_test.rs # integration test
└── examples/               # tantangan / latihan
```

---

## Roadmap → File

### 1. Introduction
| Topik roadmap | File |
|---|---|
| What is Rust? / Why use Rust? / Environment Setup / Installing Rust & Cargo / IDEs / Rust REPL (Playground) | `01_intro_hello_world.rs` |

### 2. Language Basics
| Topik roadmap | File |
|---|---|
| Variables, DataTypes and Constants | `02_variables_datatypes_constants.rs` |
| Control Flow and Constructs | `03_control_flow.rs` |
| Functions and Method Syntax | `04_functions_methods.rs` |
| Pattern Matching & Destructuring | `05_pattern_matching_destructuring.rs` |
| Enums | `06_enums.rs` |
| Structs | `07_structs.rs` |
| Traits | `08_traits.rs` |
| Impl Blocks | `09_impl_blocks.rs` |
| Data Structures: Integer, Boolean, Float, Character, Tuple, String, Array | `10_primitive_types_string_array.rs` |
| Data Structures: Vector, Hashmap, Hashset | `11_vector_hashmap_hashset.rs` |
| Data Structures: LinkedList, Stack, Queue, Binary Heap | `12_linkedlist_stack_queue_heap.rs` |
| Ownership Rules & Memory Safety | `13_ownership_rules.rs` |
| Borrowing, References and Slices | `14_borrowing_references_slices.rs` |
| Deep Dive: Stack vs Heap | `15_stack_vs_heap.rs` |
| Advanced: BTreeMap, BTreeSet | `16_btreemap_btreeset.rs` |
| Advanced: Box, Rc, Arc (+RefCell, Weak) | `17_smart_pointers_box_rc_arc.rs` |
| Advanced: Mutex, RwLock, Channels | `18_mutex_rwlock_channels.rs` |

### 3. Error Handling
| Topik roadmap | File |
|---|---|
| Option and Result Enumerations | `19_option_result.rs` |
| Propagating Errors and `?` Operator | `20_error_propagation_question_mark.rs` |
| Custom Error Types and Traits | `21_custom_error_types.rs` |

### 4. Modules & Crates
| Topik roadmap | File |
|---|---|
| Code Organization & Namespacing | `22_modules_namespacing.rs` + `src/lib.rs`, `src/matematika.rs`, `src/geometri/` |
| Dependency Management with Cargo / Publishing on Crates.io | `23_cargo_dependency_publish.rs` |

### 5. Testing
| Topik roadmap | File |
|---|---|
| Unit & Integration Testing | `24_unit_integration_testing.rs` + `tests/integration_test.rs` |
| Mocking & Property Based Testing | `25_mocking_property_testing.rs` |

### 6. Concurrency & Parallelism
| Topik roadmap | File |
|---|---|
| Threads, Channels and Message Passing | `26_threads_channels_message_passing.rs` |
| Atomic Operations & Memory Barriers | `27_atomics_memory_barriers.rs` |
| Futures and Async/Await Paradigm | `28_async_await.rs` (executor mini tanpa tokio) |

### 7. Traits & Generics
| Topik roadmap | File |
|---|---|
| Trait Definitions & Implementations | `29_trait_definitions_implementations.rs` |
| Trait Bounds and Associated Types | `30_trait_bounds_associated_types.rs` |
| Generics & Type-Level Programming | `31_generics_type_level.rs` |

### 8. Lifetimes & Borrow Checker
| Topik roadmap | File |
|---|---|
| Explicit Lifetime Annotations | `32_explicit_lifetime_annotations.rs` |
| Lifetime Elision Rules | `33_lifetime_elision_rules.rs` |
| Covariant & Contravariant Lifetimes | `34_covariant_contravariant_lifetimes.rs` |

### 9. Macros & Metaprogramming
| Topik roadmap | File |
|---|---|
| Declarative Macros with `macro_rules!` | `35_declarative_macros.rs` |
| Procedural Macros & Custom Derive | `36_procedural_macros_custom_derive.rs` |
| Domain Specific Languages (DSLs) | `37_domain_specific_languages.rs` |

### 10. Ecosystem, Documentation, Debugging, Performance
| Topik roadmap | File |
|---|---|
| Web (Axum, Actix, Leptos, Loco, Rocket), Async (Tokio, async-std, smol), Networking (reqwest, hyper, quinn), Serialization (Serde), Database (Diesel, sqlx, rusqlite), Cryptography, CLI (clap), Game (bevy...), GUI (tauri, iced...), Embedded, WASM | `38_ecosystem_libraries.rs` |
| Documenting with `rustdoc` | `39_rustdoc.rs` |
| Debugging (rust-gdb, rust-lldb) / Performance & Profiling (Criterion.rs) | `40_debugging_profiling.rs` |

### Tantangan (`examples/`)
| File | Melatih |
|---|---|
| `tantangan_01_fizzbuzz.rs` | if/else, match tuple, iterator |
| `tantangan_02_manipulasi_string.rs` | String, char, iterator, searching |
| `tantangan_03_hashmap_nilai_siswa.rs` | parse CSV, Vec, HashMap, BTreeMap, struct + lifetime |
| `tantangan_04_bank_error_handling.rs` | struct, enum, custom error, `?` |
| `tantangan_05_tebak_angka.rs` | stdin, loop, `Ordering` (interaktif) |
| `tantangan_06_todo_cli.rs` | argumen CLI, file I/O, enum perintah |

---

## Cheatsheet Python → Rust

| Python | Rust |
|---|---|
| `x = 5` | `let x = 5;` (immutable) / `let mut x = 5;` |
| `int`, `float`, `bool`, `str` | `i32`/`i64`/`u8`/..., `f64`, `bool`, `&str` / `String` |
| `None` | `Option<T>` → `Some(v)` / `None` |
| `try / except` | `Result<T, E>` + `match` / `?` |
| `raise` | `return Err(...)` atau `panic!()` |
| `list` | `Vec<T>` → `vec![1, 2, 3]` |
| `tuple` | `(i32, &str)` |
| `dict` | `HashMap<K, V>` (urut: `BTreeMap`) |
| `set` | `HashSet<T>` (urut: `BTreeSet`) |
| `collections.deque` | `VecDeque<T>` |
| `heapq` | `BinaryHeap<T>` (+ `Reverse` untuk min-heap) |
| `f"halo {nama}"` | `format!("halo {nama}")` |
| `print(x)` | `println!("{x}")` / `println!("{:?}", x)` |
| `len(x)` | `x.len()` |
| `for i, v in enumerate(xs)` | `for (i, v) in xs.iter().enumerate()` |
| `range(0, 10, 2)` | `(0..10).step_by(2)` |
| `[x*x for x in xs if x > 0]` | `xs.iter().filter(\|&&x\| x > 0).map(\|x\| x * x).collect::<Vec<_>>()` |
| `lambda x: x + 1` | `\|x\| x + 1` |
| `def f(a: int) -> int:` | `fn f(a: i32) -> i32 { ... }` |
| `class` | `struct` + `impl` |
| `@dataclass` | `#[derive(Debug, Clone, PartialEq, Default)]` |
| `__str__` / `__repr__` | `impl Display` / `#[derive(Debug)]` |
| ABC / interface | `trait` |
| `match` (3.10+) | `match` (wajib exhaustive) |
| `with open(...)` | RAII: file ditutup otomatis saat keluar scope (`Drop`) |
| `import modul` | `mod modul;` + `use crate::modul::item;` |
| `pip install x` | `cargo add x` |
| `requirements.txt` / `venv` | `Cargo.toml` / `Cargo.lock` (per project otomatis) |
| `pytest` | `cargo test` (`#[test]`, `assert_eq!`) |
| `threading.Lock` | `Mutex<T>` (+ `Arc` untuk dibagi antar thread) |
| `queue.Queue` | `std::sync::mpsc::channel` |
| `asyncio` | `async`/`.await` + runtime `tokio` |
| `argparse` | `std::env::args()` / crate `clap` |
| `json` | crate `serde` + `serde_json` |
| `requests` | crate `reqwest` |

## Cheatsheet Ownership & Borrowing

```text
3 aturan ownership:
  1. tiap value punya 1 owner
  2. hanya 1 owner dalam satu waktu
  3. owner keluar scope → value di-drop

Borrowing:
  &T      → banyak boleh bersamaan (read-only)
  &mut T  → hanya 1, dan tidak boleh bersamaan dengan &T

Copy  : i32, f64, bool, char, &T, tuple/array berisi Copy  → assignment = salin
Move  : String, Vec, Box, HashMap, struct biasa            → assignment = pindah owner
Clone : .clone()                                           → salin eksplisit (deep copy)
```

| Butuh | Pakai |
|---|---|
| data di heap, 1 owner | `Box<T>` |
| banyak owner, 1 thread | `Rc<T>` |
| banyak owner + bisa diubah, 1 thread | `Rc<RefCell<T>>` |
| banyak owner, multi-thread | `Arc<T>` |
| banyak owner + bisa diubah, multi-thread | `Arc<Mutex<T>>` / `Arc<RwLock<T>>` |
| counter/flag antar thread | `AtomicUsize`, `AtomicBool` |
| reference tanpa menambah count | `Weak<T>` |

## Cheatsheet Cargo

```powershell
cargo new nama / cargo new --lib nama
cargo build [--release]      cargo run [--bin x | --example x] [-- argumen]
cargo check                  cargo test [nama_test] [-- --nocapture]
cargo fmt                    cargo clippy
cargo doc --open             cargo add crate [--features f] / cargo remove crate
cargo tree                   cargo update
cargo bench                  cargo publish [--dry-run]
```

## Referensi
- Roadmap: <https://roadmap.sh/rust>
- The Rust Book: <https://doc.rust-lang.org/book/> (versi Indonesia komunitas juga tersedia)
- Rust by Example: <https://doc.rust-lang.org/rust-by-example/>
- Rustlings (latihan interaktif): <https://github.com/rust-lang/rustlings>
- Playground: <https://play.rust-lang.org>
- Std docs: <https://doc.rust-lang.org/std/>
- Crate pilihan: <https://blessed.rs>
