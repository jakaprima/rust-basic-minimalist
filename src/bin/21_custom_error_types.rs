// ============================================================
// 21. CUSTOM ERROR TYPES AND TRAITS
// roadmap: Error Handling
// Jalankan: cargo run --bin 21_custom_error_types
// ============================================================
// Untuk library/aplikasi serius, buat tipe error sendiri (biasanya enum):
//   1. implement std::fmt::Display  -> pesan untuk user
//   2. implement std::error::Error  -> supaya kompatibel dengan ekosistem (Box<dyn Error>)
//   3. implement From<ErrorLain>     -> supaya `?` bisa konversi otomatis
//
// Di dunia nyata sering pakai crate:
//   - `thiserror` -> derive macro untuk membuat custom error (untuk LIBRARY)
//   - `anyhow`    -> error dinamis + context, praktis (untuk APLIKASI)

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum TransferError {
    SaldoKurang { saldo: u64, diminta: u64 },
    RekeningTidakAda(String),
    InputTidakValid(ParseIntError),
}

// 1. Display
impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransferError::SaldoKurang { saldo, diminta } => {
                write!(f, "saldo kurang: punya {saldo}, butuh {diminta}")
            }
            TransferError::RekeningTidakAda(no) => write!(f, "rekening {no} tidak ditemukan"),
            TransferError::InputTidakValid(e) => write!(f, "input jumlah tidak valid: {e}"),
        }
    }
}

// 2. Error trait (source() opsional: menunjuk penyebab error)
impl std::error::Error for TransferError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TransferError::InputTidakValid(e) => Some(e),
            _ => None,
        }
    }
}

// 3. From -> `?` otomatis mengubah ParseIntError jadi TransferError
impl From<ParseIntError> for TransferError {
    fn from(e: ParseIntError) -> Self {
        TransferError::InputTidakValid(e)
    }
}

struct Bank {
    rekening: Vec<(String, u64)>,
}

impl Bank {
    fn saldo_mut(&mut self, no: &str) -> Result<&mut u64, TransferError> {
        self.rekening
            .iter_mut()
            .find(|(n, _)| n == no)
            .map(|(_, s)| s)
            .ok_or_else(|| TransferError::RekeningTidakAda(no.to_string()))
    }

    fn transfer(&mut self, dari: &str, ke: &str, jumlah_teks: &str) -> Result<(), TransferError> {
        let jumlah: u64 = jumlah_teks.parse()?; // ParseIntError -> TransferError via From
        // pastikan tujuan ada
        self.saldo_mut(ke)?;
        let saldo_dari = self.saldo_mut(dari)?;
        if *saldo_dari < jumlah {
            return Err(TransferError::SaldoKurang {
                saldo: *saldo_dari,
                diminta: jumlah,
            });
        }
        *saldo_dari -= jumlah;
        *self.saldo_mut(ke)? += jumlah;
        Ok(())
    }
}

// Error trait object: fungsi bisa mengembalikan custom error sebagai Box<dyn Error>
fn jalankan(bank: &mut Bank) -> Result<(), Box<dyn std::error::Error>> {
    bank.transfer("A", "B", "10")?;
    Ok(())
}

fn main() {
    let mut bank = Bank {
        rekening: vec![("A".into(), 100), ("B".into(), 50)],
    };

    let kasus = [("A", "B", "30"), ("A", "B", "1000"), ("A", "Z", "5"), ("A", "B", "sepuluh")];
    for (dari, ke, jml) in kasus {
        match bank.transfer(dari, ke, jml) {
            Ok(()) => println!("transfer {dari}->{ke} {jml}: OK"),
            Err(e) => {
                println!("transfer {dari}->{ke} {jml}: GAGAL -> {e}");
                // Pattern match pada jenis error tertentu
                if let TransferError::SaldoKurang { diminta, .. } = &e {
                    println!("   (saran: kurangi jumlah dari {diminta})");
                }
                if let Some(sumber) = std::error::Error::source(&e) {
                    println!("   penyebab: {sumber}");
                }
            }
        }
    }
    println!("saldo akhir: {:?}", bank.rekening);

    if let Err(e) = jalankan(&mut bank) {
        println!("error: {e}");
    }
    println!("saldo akhir: {:?}", bank.rekening);
}
