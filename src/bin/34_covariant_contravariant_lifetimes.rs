// ============================================================
// 34. COVARIANT & CONTRAVARIANT LIFETIMES (Variance)
// roadmap: Lifetimes & Borrow Checker
// Jalankan: cargo run --bin 34_covariant_contravariant_lifetimes
// ============================================================
//
// SUBTYPING lifetime:  'panjang : 'pendek   (dibaca: 'panjang "outlives" 'pendek)
// Artinya reference yang hidup lebih lama boleh dipakai di tempat yang butuh lebih pendek.
// &'static str adalah "subtype" dari &'a str.
//
// VARIANCE = bagaimana subtyping parameter "diteruskan" ke tipe pembungkus:
//
// | Tipe              | terhadap 'a   | terhadap T    |
// |-------------------|---------------|---------------|
// | &'a T             | covariant     | covariant     |
// | &'a mut T         | covariant     | INVARIANT     |
// | Box<T>, Vec<T>    |               | covariant     |
// | Cell<T>, RefCell<T>|              | INVARIANT     |
// | fn(T) -> U        |               | CONTRAvariant di T, covariant di U |
//
// COVARIANT     : boleh "dipendekkan" (&'static -> &'a). Paling umum & intuitif.
// INVARIANT     : harus SAMA persis, tidak boleh dipendekkan/dipanjangkan.
//                 (&mut T invariant di T: kalau tidak, kita bisa menulis data berumur
//                  pendek ke tempat yang mengharapkan umur panjang -> dangling!)
// CONTRAVARIANT : kebalikan. fn(&'a str) bisa dipakai di tempat yang butuh fn(&'static str),
//                 karena function yang menerima input berumur pendek pasti bisa
//                 menerima input berumur panjang.

// ---------- COVARIANCE ----------
fn pakai_singkat<'a>(s: &'a str, _penanda: &'a ()) -> &'a str {
    s
}

// ---------- INVARIANCE &mut T ----------
// Fungsi ini menulis reference ber-lifetime 'a ke dalam vektor ber-lifetime 'a.
fn tambahkan<'a>(v: &mut Vec<&'a str>, s: &'a str) {
    v.push(s);
}

// ---------- CONTRAVARIANCE fn ----------
// Membutuhkan function yang menerima &'static str
fn panggil_dengan_static(f: fn(&'static str) -> usize) -> usize {
    f("data static")
}
// Function ini menerima &str dengan lifetime APA PUN (lebih umum)
fn panjang_apa_pun(s: &str) -> usize {
    s.len()
}

// ---------- PhantomData untuk mengatur variance ----------
use std::marker::PhantomData;
// Covariant terhadap 'a (seperti menyimpan &'a T)
#[allow(dead_code)]
struct IterSlice<'a, T> {
    ptr: *const T,
    _marker: PhantomData<&'a T>,
}
// Invariant terhadap T (misal untuk handle/ID yang tidak boleh ditukar tipenya)
#[allow(dead_code)]
struct IdInvariant<T> {
    id: u32,
    _marker: PhantomData<fn(T) -> T>,
}

fn main() {
    // COVARIANT: &'static str dipakai sebagai &'a str yang lebih pendek
    let statis: &'static str = "aku hidup selamanya";
    {
        let lokal = ();
        let hasil = pakai_singkat(statis, &lokal); // 'static dipendekkan menjadi lifetime `lokal`
        println!("covariant: {hasil}");
    }

    // Vec<&'static str> boleh dipakai sebagai Vec<&'a str> (covariant di T)
    let v_static: Vec<&'static str> = vec!["a", "b"];
    let v_pendek: Vec<&str> = v_static; // OK
    println!("vec covariant: {:?}", v_pendek);

    // INVARIANT: &mut Vec<&'static str> TIDAK boleh menerima &'a str yang lebih pendek
    let mut daftar: Vec<&'static str> = vec!["static"];
    tambahkan(&mut daftar, "literal juga static"); // OK
    // {
    //     let s = String::from("sementara");
    //     tambahkan(&mut daftar, &s);   // ERROR: `s` does not live long enough
    // }                                 // kalau diizinkan, daftar akan berisi dangling reference
    println!("invariant: {:?}", daftar);

    // Tapi kalau vektornya sendiri berlifetime pendek, tidak masalah:
    let s = String::from("sementara");
    let mut daftar_pendek: Vec<&str> = vec!["static"];
    tambahkan(&mut daftar_pendek, &s);
    println!("ok: {:?}", daftar_pendek);

    // CONTRAVARIANT: fn(&'a str) (lebih umum) dipakai di tempat fn(&'static str)
    println!("contravariant: {}", panggil_dengan_static(panjang_apa_pun));

    let it: IterSlice<'_, i32> = IterSlice { ptr: std::ptr::null(), _marker: PhantomData };
    let id: IdInvariant<String> = IdInvariant { id: 1, _marker: PhantomData };
    println!("struct phantom dibuat: {} {}", it.ptr.is_null(), id.id);

    // Dalam praktik sehari-hari, variance jarang perlu dipikirkan.
    // Paling penting diingat: &mut T itu INVARIANT -> sumber error "does not live long enough"
    // yang kadang membingungkan.
}
