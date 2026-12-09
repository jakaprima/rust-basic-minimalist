// TANTANGAN 06: Todo CLI dengan penyimpanan file (enum, struct, Vec, file I/O, error handling)
// Jalankan:
//   cargo run --example tantangan_06_todo_cli -- add "belajar ownership"
//   cargo run --example tantangan_06_todo_cli -- add "latihan lifetime"
//   cargo run --example tantangan_06_todo_cli -- list
//   cargo run --example tantangan_06_todo_cli -- done 1
//   cargo run --example tantangan_06_todo_cli -- remove 2
//   cargo run --example tantangan_06_todo_cli -- clear
// (argumen setelah `--` diteruskan ke program, dibaca dengan std::env::args seperti sys.argv)
//
// SOAL:
// - Parse argumen menjadi enum Perintah.
// - Simpan todo ke file teks "todo.txt" di folder temp, format: "<0|1>\t<judul>" per baris.
// - Tangani error: perintah tidak dikenal, id bukan angka, id tidak ada.

use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug)]
enum Perintah {
    Add(String),
    List,
    Done(usize),
    Remove(usize),
    Clear,
}

#[derive(Debug)]
struct Todo {
    selesai: bool,
    judul: String,
}

fn file_todo() -> PathBuf {
    env::temp_dir().join("rust_belajar_todo.txt")
}

fn parse_args(args: &[String]) -> Result<Perintah, String> {
    let ambil_id = |s: Option<&String>| -> Result<usize, String> {
        let s = s.ok_or("id wajib diisi")?;
        s.parse::<usize>().map_err(|_| format!("id '{s}' bukan angka"))
    };
    match args.first().map(String::as_str) {
        Some("add") => {
            let judul = args[1..].join(" ");
            if judul.is_empty() {
                Err("judul todo kosong".into())
            } else {
                Ok(Perintah::Add(judul))
            }
        }
        Some("list") | None => Ok(Perintah::List),
        Some("done") => Ok(Perintah::Done(ambil_id(args.get(1))?)),
        Some("remove") => Ok(Perintah::Remove(ambil_id(args.get(1))?)),
        Some("clear") => Ok(Perintah::Clear),
        Some(lain) => Err(format!("perintah tidak dikenal: {lain}")),
    }
}

fn muat() -> Vec<Todo> {
    let isi = fs::read_to_string(file_todo()).unwrap_or_default(); // file belum ada -> kosong
    isi.lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(s, j)| Todo { selesai: s == "1", judul: j.to_string() })
        .collect()
}

fn simpan(todos: &[Todo]) -> std::io::Result<()> {
    let isi: String = todos
        .iter()
        .map(|t| format!("{}\t{}\n", if t.selesai { 1 } else { 0 }, t.judul))
        .collect();
    fs::write(file_todo(), isi)
}

fn index_valid(todos: &[Todo], id: usize) -> Result<usize, String> {
    if id == 0 || id > todos.len() {
        Err(format!("todo #{id} tidak ada"))
    } else {
        Ok(id - 1)
    }
}

fn jalankan(p: Perintah) -> Result<(), String> {
    let mut todos = muat();
    match p {
        Perintah::Add(judul) => {
            println!("ditambahkan: {judul}");
            todos.push(Todo { selesai: false, judul });
        }
        Perintah::List => {
            if todos.is_empty() {
                println!("(belum ada todo)");
            }
            for (i, t) in todos.iter().enumerate() {
                println!("{:>2}. [{}] {}", i + 1, if t.selesai { "x" } else { " " }, t.judul);
            }
            return Ok(());
        }
        Perintah::Done(id) => {
            let i = index_valid(&todos, id)?;
            todos[i].selesai = true;
            println!("selesai: {}", todos[i].judul);
        }
        Perintah::Remove(id) => {
            let i = index_valid(&todos, id)?;
            println!("dihapus: {}", todos.remove(i).judul);
        }
        Perintah::Clear => {
            todos.clear();
            println!("semua todo dihapus");
        }
    }
    simpan(&todos).map_err(|e| format!("gagal menyimpan: {e}"))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect(); // skip nama program
    let hasil = parse_args(&args).and_then(jalankan);
    if let Err(e) = hasil {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
    println!("(file: {})", file_todo().display());
}
