//! Submodule `geometri::bentuk`.

// `super` = module induk (geometri), `crate` = root crate (lib.rs)
use super::Luas;

/// Lingkaran dengan jari-jari tertentu.
#[derive(Debug, Clone, Copy)]
pub struct Lingkaran {
    pub r: f64,
}

/// Persegi panjang. Field private -> harus dibuat lewat `PersegiPanjang::new`.
#[derive(Debug)]
pub struct PersegiPanjang {
    panjang: f64,
    lebar: f64,
}

impl PersegiPanjang {
    /// Membuat persegi panjang. Panjang/lebar negatif dijadikan 0.
    pub fn new(panjang: f64, lebar: f64) -> Self {
        Self {
            panjang: panjang.max(0.0),
            lebar: lebar.max(0.0),
        }
    }
}

impl Luas for Lingkaran {
    fn luas(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
}

impl Luas for PersegiPanjang {
    fn luas(&self) -> f64 {
        self.panjang * self.lebar
    }
}

/// Hanya terlihat di dalam crate ini (bukan untuk user library).
pub(crate) fn satuan() -> &'static str {
    "cm²"
}

/// Format luas dengan satuan.
pub fn format_luas(b: &dyn Luas) -> String {
    format!("{:.2} {}", b.luas(), satuan())
}
