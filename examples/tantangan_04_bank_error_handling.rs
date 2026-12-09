// TANTANGAN 04: Struct, impl, enum, custom error, ? operator (materi 06-09, 19-21)
// Jalankan: cargo run --example tantangan_04_bank_error_handling
//
// SOAL: Buat sistem bank sederhana.
// - Bank menyimpan banyak Akun (id: u32, nama, saldo: u64).
// - Operasi: buka_akun, setor, tarik, transfer. Semua mengembalikan Result<_, BankError>.
// - BankError: AkunTidakAda(u32), SaldoKurang { butuh, ada }, JumlahNol.
// - Implement Display untuk BankError.
// - Simpan riwayat transaksi (enum Transaksi) dan cetak di akhir.

use std::collections::HashMap;
use std::fmt;

#[derive(Debug)]
enum BankError {
    AkunTidakAda(u32),
    SaldoKurang { butuh: u64, ada: u64 },
    JumlahNol,
}

impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BankError::AkunTidakAda(id) => write!(f, "akun #{id} tidak ada"),
            BankError::SaldoKurang { butuh, ada } => write!(f, "saldo kurang (butuh {butuh}, ada {ada})"),
            BankError::JumlahNol => write!(f, "jumlah harus > 0"),
        }
    }
}
impl std::error::Error for BankError {}

#[derive(Debug)]
enum Transaksi {
    Setor { id: u32, jumlah: u64 },
    Tarik { id: u32, jumlah: u64 },
    Transfer { dari: u32, ke: u32, jumlah: u64 },
}

#[derive(Debug)]
struct Akun {
    nama: String,
    saldo: u64,
}

#[derive(Default)]
struct Bank {
    akun: HashMap<u32, Akun>,
    id_berikut: u32,
    riwayat: Vec<Transaksi>,
}

impl Bank {
    fn buka_akun(&mut self, nama: &str) -> u32 {
        self.id_berikut += 1;
        self.akun.insert(self.id_berikut, Akun { nama: nama.into(), saldo: 0 });
        self.id_berikut
    }

    fn akun_mut(&mut self, id: u32) -> Result<&mut Akun, BankError> {
        self.akun.get_mut(&id).ok_or(BankError::AkunTidakAda(id))
    }

    fn setor(&mut self, id: u32, jumlah: u64) -> Result<u64, BankError> {
        if jumlah == 0 {
            return Err(BankError::JumlahNol);
        }
        let a = self.akun_mut(id)?;
        a.saldo += jumlah;
        let saldo = a.saldo;
        self.riwayat.push(Transaksi::Setor { id, jumlah });
        Ok(saldo)
    }

    fn tarik(&mut self, id: u32, jumlah: u64) -> Result<u64, BankError> {
        if jumlah == 0 {
            return Err(BankError::JumlahNol);
        }
        let a = self.akun_mut(id)?;
        if a.saldo < jumlah {
            return Err(BankError::SaldoKurang { butuh: jumlah, ada: a.saldo });
        }
        a.saldo -= jumlah;
        let saldo = a.saldo;
        self.riwayat.push(Transaksi::Tarik { id, jumlah });
        Ok(saldo)
    }

    fn transfer(&mut self, dari: u32, ke: u32, jumlah: u64) -> Result<(), BankError> {
        self.akun_mut(ke)?; // validasi tujuan dulu supaya tidak "uang hilang"
        self.tarik(dari, jumlah)?;
        self.setor(ke, jumlah)?;
        // ganti 2 riwayat terakhir (tarik + setor) menjadi 1 transfer
        self.riwayat.truncate(self.riwayat.len() - 2);
        self.riwayat.push(Transaksi::Transfer { dari, ke, jumlah });
        Ok(())
    }
}

fn skenario(bank: &mut Bank) -> Result<(), Box<dyn std::error::Error>> {
    let ani = bank.buka_akun("Ani");
    let budi = bank.buka_akun("Budi");
    bank.setor(ani, 500)?;
    bank.transfer(ani, budi, 200)?;
    bank.tarik(budi, 50)?;
    println!("skenario normal OK");

    // percobaan yang gagal (ditangani satu per satu)
    for (label, hasil) in [
        ("tarik berlebih", bank.tarik(budi, 9999).map(|_| ())),
        ("akun tidak ada", bank.setor(42, 10).map(|_| ())),
        ("jumlah nol", bank.setor(ani, 0).map(|_| ())),
        ("transfer ke akun hilang", bank.transfer(ani, 77, 10)),
    ] {
        if let Err(e) = hasil {
            println!("{label:<24} -> GAGAL: {e}");
        }
    }
    Ok(())
}

fn main() {
    let mut bank = Bank::default();
    if let Err(e) = skenario(&mut bank) {
        println!("error tak terduga: {e}");
    }

    let mut ids: Vec<_> = bank.akun.keys().copied().collect();
    ids.sort();
    for id in ids {
        let a = &bank.akun[&id];
        println!("#{id} {} saldo {}", a.nama, a.saldo);
    }
    println!("riwayat:");
    for t in &bank.riwayat {
        println!("  {:?}", t);
    }
}
