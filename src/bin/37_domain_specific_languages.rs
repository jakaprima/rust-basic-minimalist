// ============================================================
// 37. DOMAIN SPECIFIC LANGUAGES (DSLs)
// roadmap: Macros & Metaprogramming
// Jalankan: cargo run --bin 37_domain_specific_languages
// ============================================================
//
// DSL = "bahasa mini" khusus untuk satu domain (SQL, HTML, routing, state machine, test).
// Di Rust, DSL dibuat dengan:
//   1. macro_rules!  -> sintaks custom, diproses saat compile (contoh di file ini)
//   2. proc macro    -> parsing lebih bebas (contoh nyata: html! di yew, sqlx::query!, view! di leptos)
//   3. builder / fluent API -> "internal DSL" murni lewat method chaining
//
// Contoh nyata di ekosistem:
//   json!({"nama": "ani", "umur": 20})                       (serde_json)
//   view! { <p>"Halo " {nama}</p> }                           (leptos)
//   Router::new().route("/", get(handler))                    (axum, fluent API)

use std::collections::HashMap;
use std::fmt;

// ---------------- DSL 1: JSON-like literal ----------------
#[derive(Debug, Clone)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Json::Null => write!(f, "null"),
            Json::Bool(b) => write!(f, "{b}"),
            Json::Num(n) => write!(f, "{n}"),
            Json::Str(s) => write!(f, "\"{s}\""),
            Json::Arr(a) => {
                let isi: Vec<String> = a.iter().map(|x| x.to_string()).collect();
                write!(f, "[{}]", isi.join(","))
            }
            Json::Obj(o) => {
                let isi: Vec<String> = o.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
                write!(f, "{{{}}}", isi.join(","))
            }
        }
    }
}

impl From<bool> for Json {
    fn from(b: bool) -> Self {
        Json::Bool(b)
    }
}
impl From<i32> for Json {
    fn from(n: i32) -> Self {
        Json::Num(n as f64)
    }
}
impl From<f64> for Json {
    fn from(n: f64) -> Self {
        Json::Num(n)
    }
}
impl From<&str> for Json {
    fn from(s: &str) -> Self {
        Json::Str(s.to_string())
    }
}

macro_rules! json {
    (null) => { Json::Null };
    ([ $($elem:tt),* $(,)? ]) => { Json::Arr(vec![ $( json!($elem) ),* ]) };
    ({ $($k:literal : $v:tt),* $(,)? }) => {
        Json::Obj(vec![ $( ($k.to_string(), json!($v)) ),* ])
    };
    ($other:expr) => { Json::from($other) };
}

// ---------------- DSL 2: State machine ----------------
macro_rules! state_machine {
    (
        nama: $nama:ident,
        state: [ $($state:ident),* $(,)? ],
        awal: $awal:ident,
        transisi: { $( $dari:ident --$event:ident--> $ke:ident ),* $(,)? }
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        #[allow(dead_code)]
        enum $nama { $( $state ),* }

        impl $nama {
            fn awal() -> Self { $nama::$awal }
            fn kirim(self, event: &str) -> Option<Self> {
                $(
                    if self == $nama::$dari && event == stringify!($event) {
                        return Some($nama::$ke);
                    }
                )*
                None
            }
        }
    };
}

state_machine! {
    nama: Pintu,
    state: [Tertutup, Terbuka, Terkunci],
    awal: Tertutup,
    transisi: {
        Tertutup --buka--> Terbuka,
        Terbuka  --tutup--> Tertutup,
        Tertutup --kunci--> Terkunci,
        Terkunci --buka_kunci--> Tertutup,
    }
}

// ---------------- DSL 3: fluent query builder (internal DSL) ----------------
#[derive(Default)]
struct Query {
    tabel: String,
    kolom: Vec<String>,
    kondisi: Vec<String>,
    urut: Option<String>,
    batas: Option<u32>,
}
impl Query {
    fn from(tabel: &str) -> Self {
        Query { tabel: tabel.into(), ..Default::default() }
    }
    fn select(mut self, k: &[&str]) -> Self {
        self.kolom = k.iter().map(|s| s.to_string()).collect();
        self
    }
    fn r#where(mut self, k: &str) -> Self {
        // r#where = raw identifier (where adalah keyword)
        self.kondisi.push(k.into());
        self
    }
    fn order_by(mut self, k: &str) -> Self {
        self.urut = Some(k.into());
        self
    }
    fn limit(mut self, n: u32) -> Self {
        self.batas = Some(n);
        self
    }
    fn build(&self) -> String {
        let kolom = if self.kolom.is_empty() { "*".to_string() } else { self.kolom.join(", ") };
        let mut q = format!("SELECT {kolom} FROM {}", self.tabel);
        if !self.kondisi.is_empty() {
            q += &format!(" WHERE {}", self.kondisi.join(" AND "));
        }
        if let Some(u) = &self.urut {
            q += &format!(" ORDER BY {u}");
        }
        if let Some(n) = self.batas {
            q += &format!(" LIMIT {n}");
        }
        q
    }
}

// ---------------- DSL 4: routing table ----------------
macro_rules! routes {
    ($( $method:ident $path:literal => $handler:expr ),* $(,)?) => {{
        let mut r: HashMap<(String, String), fn() -> String> = HashMap::new();
        $( r.insert((stringify!($method).to_string(), $path.to_string()), $handler); )*
        r
    }};
}
fn home() -> String {
    "Selamat datang".into()
}
fn daftar_user() -> String {
    "[ani, budi]".into()
}

fn main() {
    let data = json!({
        "nama": "Jaka",
        "umur": 30,
        "aktif": true,
        "skill": ["rust", "python"],
        "alamat": { "kota": "Bandung" },
        "catatan": null
    });
    println!("json DSL: {data}");

    let mut pintu = Pintu::awal();
    for ev in ["buka", "kunci", "tutup", "kunci", "buka", "buka_kunci", "buka"] {
        match pintu.kirim(ev) {
            Some(baru) => {
                println!("{:?} --{ev}--> {:?}", pintu, baru);
                pintu = baru;
            }
            None => println!("{:?}: event '{ev}' tidak valid", pintu),
        }
    }

    let sql = Query::from("users")
        .select(&["id", "nama"])
        .r#where("umur > 17")
        .r#where("aktif = true")
        .order_by("nama")
        .limit(10)
        .build();
    println!("query: {sql}");

    let router = routes! {
        GET "/" => home,
        GET "/users" => daftar_user,
    };
    for path in ["/", "/users", "/404"] {
        match router.get(&("GET".to_string(), path.to_string())) {
            Some(h) => println!("GET {path} -> {}", h()),
            None => println!("GET {path} -> 404"),
        }
    }
}
