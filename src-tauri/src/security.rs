//! Keamanan path keluaran: traversal ditolak, nama reserved
//! Windows ditolak, tabrakan nama diberi nomor, tulis atomik
//! lewat berkas sementara lalu rename.

use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Nama berkas keluaran harus satu komponen polos: tanpa pemisah
/// path, tanpa .., tanpa aliran data alternatif, bukan reserved.
pub fn validate_file_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("nama berkas kosong".to_string());
    }
    if name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(format!("nama berkas {name} mengandung karakter terlarang"));
    }
    let path = Path::new(name);
    let mut comps = path.components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => return Err(format!("nama berkas {name} bukan nama polos")),
    }
    let stem = name.split('.').next().unwrap_or(name);
    if RESERVED.contains(&stem.to_ascii_uppercase().as_str()) {
        return Err(format!("nama berkas {name} adalah nama reserved Windows"));
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Err(format!("nama berkas {name} berakhir titik atau spasi"));
    }
    Ok(())
}

/// Gabung folder tujuan dan nama berkas dengan aman. Hasil harus
/// tetap di dalam folder tujuan.
pub fn safe_join(dir: &Path, file_name: &str) -> Result<PathBuf, String> {
    validate_file_name(file_name)?;
    let joined = dir.join(file_name);
    // Periksa komponen: tidak boleh ada ParentDir sesudah gabung.
    for comp in joined.components() {
        if matches!(comp, Component::ParentDir) {
            return Err("path tujuan keluar dari folder tujuan".to_string());
        }
    }
    Ok(joined)
}

/// Bila path sudah ada, tambah nomor: nama (1).jpg, nama (2).jpg.
/// Tidak pernah menimpa diam-diam.
pub fn unique_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "hasil".to_string());
    let ext = path
        .extension()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    for n in 1..10_000 {
        let name = if ext.is_empty() {
            format!("{stem} ({n})")
        } else {
            format!("{stem} ({n}).{ext}")
        };
        let candidate = parent.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    path.to_path_buf()
}

/// Tulis berkas sementara di folder yang sama, lalu rename.
/// Gagal di tengah tidak meninggalkan hasil setengah jadi dengan
/// nama final. Menolak menimpa symlink atau junction tujuan.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err("tujuan adalah symlink, ditolak".to_string());
        }
    }
    let parent = path
        .parent()
        .ok_or_else(|| "path tujuan tanpa folder".to_string())?;
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("tidak bisa membuat folder tujuan: {e}"))?;
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp = parent.join(format!(".rovira-temp-{}-{n}.tmp", std::process::id()));
    std::fs::write(&temp, bytes).map_err(|e| format!("gagal menulis berkas sementara: {e}"))?;
    match std::fs::rename(&temp, path) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&temp);
            Err(format!("gagal memindah hasil ke tujuan: {e}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traversal_ditolak() {
        let dir = Path::new("tujuan");
        assert!(safe_join(dir, "../jahat.jpg").is_err());
        assert!(safe_join(dir, "..\\jahat.jpg").is_err());
        assert!(safe_join(dir, "sub/berkas.jpg").is_err());
        assert!(safe_join(dir, "CON.jpg").is_err());
        assert!(safe_join(dir, "berkas:aliran.jpg").is_err());
        assert!(safe_join(dir, "foto-01.jpg").is_ok());
    }

    #[test]
    fn tabrakan_nama_diberi_nomor() {
        let dir = std::env::temp_dir().join(format!("rovira-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = dir.join("hasil.jpg");
        std::fs::write(&first, b"x").unwrap();
        let second = unique_path(&first);
        assert_eq!(second.file_name().unwrap(), "hasil (1).jpg");
        std::fs::write(&second, b"x").unwrap();
        let third = unique_path(&first);
        assert_eq!(third.file_name().unwrap(), "hasil (2).jpg");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
