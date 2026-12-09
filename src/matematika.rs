//! Module `matematika`: contoh module dalam 1 file (`src/matematika.rs`).

/// Menjumlahkan dua bilangan.
///
/// # Contoh
/// ```
/// use rust_basic_minimalist::matematika::tambah;
/// assert_eq!(tambah(2, 2), 4);
/// ```
pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

/// Membagi dua bilangan. Mengembalikan `None` jika pembagi nol.
///
/// ```
/// use rust_basic_minimalist::matematika::bagi;
/// assert_eq!(bagi(10, 2), Some(5));
/// assert_eq!(bagi(1, 0), None);
/// ```
pub fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

/// Cek bilangan prima.
pub fn is_prima(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    true
}

/// Fungsi private (tanpa `pub`) hanya bisa dipakai di dalam module ini & child-nya.
fn kuadrat(x: i64) -> i64 {
    x * x
}

/// Fungsi publik yang memakai fungsi private.
pub fn jumlah_kuadrat(xs: &[i64]) -> i64 {
    xs.iter().map(|&x| kuadrat(x)).sum()
}

// ---------- UNIT TEST ----------
// Unit test diletakkan di file yang sama, dalam module `tests` dengan #[cfg(test)]
// (#[cfg(test)] = hanya di-compile saat `cargo test`)
#[cfg(test)]
mod tests {
    use super::*; // ambil semua item dari module induk, termasuk yang private

    #[test]
    fn test_tambah() {
        assert_eq!(tambah(2, 3), 5);
    }

    #[test]
    fn test_private_bisa_dites() {
        assert_eq!(kuadrat(4), 16);
    }

    #[test]
    fn test_prima() {
        let prima: Vec<u64> = (0..20).filter(|&n| is_prima(n)).collect();
        assert_eq!(prima, vec![2, 3, 5, 7, 11, 13, 17, 19]);
    }
}
