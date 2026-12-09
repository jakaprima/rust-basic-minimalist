// ============================================================
// 35. DECLARATIVE MACROS with macro_rules!
// roadmap: Macros & Metaprogramming
// Jalankan: cargo run --bin 35_declarative_macros
// ============================================================
//
// Macro = kode yang MENGHASILKAN kode saat compile (metaprogramming).
// Ditandai `!`: println!, vec!, format!, assert_eq!, ...
//
// Kenapa macro, bukan function?
// - Jumlah argumen variabel (println!("{} {}", a, b))
// - Bisa menerima sintaks bebas / tipe / pola, bukan hanya nilai
// - Mengurangi boilerplate (generate impl, struct, test)
//
// FRAGMENT SPECIFIER (jenis potongan sintaks yang ditangkap):
//   $x:expr   ekspresi         $t:ty     tipe           $i:ident  nama/identifier
//   $p:pat    pattern          $b:block  { block }      $s:stmt   statement
//   $l:literal literal         $tt:tt    1 token tree   $it:item  item (fn, struct)
//   $lt:lifetime  $m:meta (isi atribut)  $v:vis (pub, pub(crate))
// REPETISI: $( ... ),*  (0+ dipisah koma)  $( ... );+ (1+ dipisah ;)  $( ... )? (0/1)

// 1. Macro paling sederhana
macro_rules! halo {
    () => {
        println!("Halo dari macro!");
    };
}

// 2. Dengan argumen, beberapa "arm" (seperti match)
macro_rules! kuadrat {
    ($x:expr) => {
        $x * $x
    };
}

macro_rules! maks {
    ($x:expr) => { $x };
    ($x:expr, $($sisa:expr),+) => {{
        let a = $x;
        let b = maks!($($sisa),+); // rekursif
        if a > b { a } else { b }
    }};
}

// 3. Repetisi: membuat HashMap seperti literal dict Python
macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = ::std::collections::HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

// 4. Membuat vec versi sendiri
macro_rules! vektor {
    () => { Vec::new() };
    ($($x:expr),+ $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($x); )+
        v
    }};
    ($elem:expr; $n:expr) => { vec![$elem; $n] };
}

// 5. Generate kode: membuat function dari ident
macro_rules! buat_fungsi {
    ($nama:ident, $pesan:literal) => {
        fn $nama() {
            println!("fungsi {} berkata: {}", stringify!($nama), $pesan);
        }
    };
}
buat_fungsi!(foo, "aku foo");
buat_fungsi!(bar, "aku bar");

// 6. Generate struct + impl (mengurangi boilerplate)
macro_rules! buat_struct {
    ($nama:ident { $($field:ident : $tipe:ty),* $(,)? }) => {
        #[derive(Debug, Default)]
        struct $nama { $($field: $tipe),* }

        impl $nama {
            fn daftar_field() -> Vec<&'static str> {
                vec![$(stringify!($field)),*]
            }
        }
    };
}
buat_struct!(Produk { nama: String, harga: u32, stok: u16 });

// 7. Implement trait untuk banyak tipe sekaligus
trait Deskripsi {
    fn deskripsi() -> String;
}
macro_rules! impl_deskripsi {
    ($($t:ty),*) => {
        $(
            impl Deskripsi for $t {
                fn deskripsi() -> String {
                    format!("{} ({} byte)", stringify!($t), std::mem::size_of::<$t>())
                }
            }
        )*
    };
}
impl_deskripsi!(u8, i32, f64, bool);

// 8. HYGIENE: variable di dalam macro tidak bentrok dengan variable di luar
macro_rules! pakai_x {
    ($e:expr) => {{
        let x = 100; // x ini terisolasi
        $e + x
    }};
}

fn main() {
    halo!();
    println!("kuadrat!(4) = {}", kuadrat!(4));
    println!("kuadrat!(1+1) = {}", kuadrat!(1 + 1)); // 4, karena $x:expr dibungkus utuh
    println!("maks = {}", maks!(3, 9, 2, 7));

    let m = hashmap! {
        "satu" => 1,
        "dua" => 2,
    };
    println!("hashmap!: satu={:?}", m.get("satu"));

    let v: Vec<i32> = vektor![1, 2, 3];
    let kosong: Vec<i32> = vektor![];
    println!("vektor!: {:?} {:?} {:?}", v, kosong, vektor![0; 3]);

    foo();
    bar();

    let p = Produk { nama: "kopi".into(), harga: 20000, stok: 5 };
    println!("{:?} field={:?}", p, Produk::daftar_field());
    println!("default: {:?}", Produk::default());

    println!("{} | {} | {}", u8::deskripsi(), f64::deskripsi(), bool::deskripsi());
    println!("{}", i32::deskripsi());

    let x = 1;
    println!("hygiene: {} (x luar tetap {x})", pakai_x!(x));

    // Macro bawaan berguna:
    // dbg!(expr)     -> print file:line + nilai, mengembalikan nilai
    // todo!()        -> placeholder, panic "not yet implemented"
    // unimplemented!() unreachable!()
    // concat!, stringify!, line!, file!, column!, include_str!, env!, cfg!
    let y = dbg!(x * 2) + 1;
    println!("y={y} di {}:{}", file!(), line!());

    // Melihat hasil ekspansi macro: cargo install cargo-expand && cargo expand --bin 35_declarative_macros
}
