// ============================================================
// 36. PROCEDURAL MACROS & CUSTOM DERIVE
// roadmap: Macros & Metaprogramming
// Jalankan: cargo run --bin 36_procedural_macros_custom_derive
// ============================================================
//
// Procedural macro = function Rust yang menerima TokenStream (kode) dan mengembalikan
// TokenStream (kode baru). Lebih kuat dari macro_rules!, tapi WAJIB berada di crate
// terpisah dengan `proc-macro = true`. Karena project ini tanpa dependency, file ini
// berisi PENJELASAN + contoh "apa yang dihasilkan" oleh derive (ditulis manual).
//
// 3 JENIS PROCEDURAL MACRO
// 1. Custom derive      : #[derive(NamaTrait)]         -> menambahkan impl untuk struct/enum
//    contoh: #[derive(Serialize, Deserialize)] (serde), #[derive(Parser)] (clap)
// 2. Attribute-like     : #[nama_attr(...)] fn/struct  -> mengubah item yang ditempeli
//    contoh: #[tokio::main], #[get("/")] (actix/rocket), #[test]
// 3. Function-like      : nama!(...)                   -> seperti macro_rules tapi diproses kode
//    contoh: sqlx::query!("SELECT ..."), html! { <div/> } (yew)
//
// ---------------- CARA MEMBUAT CUSTOM DERIVE ----------------
// Struktur workspace:
//   hello_macro/            <- crate berisi trait
//   hello_macro_derive/     <- crate proc-macro
//     Cargo.toml:
//       [lib]
//       proc-macro = true
//       [dependencies]
//       syn = { version = "2", features = ["full"] }   # parse TokenStream -> AST
//       quote = "1"                                     # AST/template -> TokenStream
//       proc-macro2 = "1"
//
//   // hello_macro_derive/src/lib.rs
//   use proc_macro::TokenStream;
//   use quote::quote;
//   use syn::{parse_macro_input, DeriveInput};
//
//   #[proc_macro_derive(HelloMacro)]
//   pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
//       let ast = parse_macro_input!(input as DeriveInput);   // parse struct
//       let nama = &ast.ident;                                // nama struct
//       let hasil = quote! {
//           impl HelloMacro for #nama {
//               fn hello_macro() {
//                   println!("Halo! Nama saya {}!", stringify!(#nama));
//               }
//           }
//       };
//       hasil.into()
//   }
//
//   // Pemakaian:
//   #[derive(HelloMacro)]
//   struct Pancake;
//   Pancake::hello_macro();   // "Halo! Nama saya Pancake!"
//
// ---------------- ATTRIBUTE MACRO ----------------
//   #[proc_macro_attribute]
//   pub fn log_waktu(attr: TokenStream, item: TokenStream) -> TokenStream { ... }
//   // pemakaian: #[log_waktu] fn proses() { ... }
//
// ---------------- FUNCTION-LIKE MACRO ----------------
//   #[proc_macro]
//   pub fn sql(input: TokenStream) -> TokenStream { ... }
//   // pemakaian: let q = sql!(SELECT * FROM users);

// =====================================================
// Di bawah ini: simulasi APA YANG DIHASILKAN derive.
// =====================================================

trait HelloMacro {
    fn hello_macro();
}

// Trait "Deskripsikan": seperti yang akan dibuat oleh #[derive(Deskripsikan)]
trait Deskripsikan {
    fn nama_tipe() -> &'static str;
    fn nama_field() -> &'static [&'static str];
    fn deskripsi(&self) -> String;
}

struct Pancake;

// Ini kode yang akan di-generate #[derive(HelloMacro)]:
impl HelloMacro for Pancake {
    fn hello_macro() {
        println!("Halo! Nama saya {}!", stringify!(Pancake));
    }
}

// Derive bawaan std juga procedural (built-in). Contoh: #[derive(Debug, Clone, PartialEq)]
#[derive(Debug, Clone, PartialEq)]
struct User {
    nama: String,
    umur: u32,
}

// Kode kurang lebih yang di-generate #[derive(Deskripsikan)] untuk User:
impl Deskripsikan for User {
    fn nama_tipe() -> &'static str {
        "User"
    }
    fn nama_field() -> &'static [&'static str] {
        &["nama", "umur"]
    }
    fn deskripsi(&self) -> String {
        format!("User {{ nama: {:?}, umur: {:?} }}", self.nama, self.umur)
    }
}

// Kita bisa MENDEKATI custom derive dengan macro_rules! (dengan keterbatasan sintaks):
macro_rules! derive_deskripsikan {
    (struct $nama:ident { $($f:ident : $t:ty),* $(,)? }) => {
        struct $nama { $($f: $t),* }
        impl Deskripsikan for $nama {
            fn nama_tipe() -> &'static str { stringify!($nama) }
            fn nama_field() -> &'static [&'static str] { &[$(stringify!($f)),*] }
            fn deskripsi(&self) -> String {
                let mut s = format!("{} {{", stringify!($nama));
                $( s.push_str(&format!(" {}: {:?},", stringify!($f), self.$f)); )*
                s.push_str(" }");
                s
            }
        }
    };
}

derive_deskripsikan! {
    struct Mobil { merk: String, tahun: u16 }
}

fn main() {
    Pancake::hello_macro();

    let u = User { nama: "Ani".into(), umur: 22 };
    println!("{:?} clone sama? {}", u, u == u.clone());
    println!("{} {:?} -> {}", User::nama_tipe(), User::nama_field(), u.deskripsi());

    let m = Mobil { merk: "Toyota".into(), tahun: 2020 };
    println!("{} {:?} -> {}", Mobil::nama_tipe(), Mobil::nama_field(), m.deskripsi());

    // Lihat hasil ekspansi derive bawaan: cargo expand --bin 36_procedural_macros_custom_derive
}
