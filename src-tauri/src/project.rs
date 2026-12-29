//! Proyek .rovira: manifest JSON berversi, tulis atomik.
//! Path eksplisit dari pengguna. Nama berkas tetap divalidasi
//! (reserved Windows, karakter terlarang) dan ekstensi wajib
//! .rovira.

use crate::security::{validate_file_name, write_atomic};
use std::path::Path;

pub const PROJECT_VERSION: u64 = 1;
const PROJECT_MAX_BYTES: usize = 10_000_000;

fn check_project_path(path: &Path) -> Result<(), String> {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .ok_or_else(|| "path proyek tanpa nama berkas".to_string())?;
    validate_file_name(&name)?;
    let ext_ok = path
        .extension()
        .map(|e| e.to_string_lossy().eq_ignore_ascii_case("rovira"))
        .unwrap_or(false);
    if !ext_ok {
        return Err("berkas proyek harus berekstensi .rovira".to_string());
    }
    if path.is_dir() {
        return Err("path proyek adalah folder".to_string());
    }
    Ok(())
}

/// Validasi JSON proyek. Objek wajib. Field version atau
/// schemaVersion bila ada harus versi yang dikenal. Bila belum
/// ada, version diisi supaya berkas tersimpan selalu berversi.
/// Mengembalikan JSON ternormalisasi untuk disimpan.
pub fn validate_project_json(text: &str) -> Result<String, String> {
    if text.len() > PROJECT_MAX_BYTES {
        return Err("proyek terlalu besar, dibatasi 10 MB".to_string());
    }
    let mut value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("JSON proyek tidak valid: {e}"))?;
    let obj = value
        .as_object_mut()
        .ok_or_else(|| "proyek harus berupa objek JSON".to_string())?;
    for key in ["version", "schemaVersion"] {
        if let Some(v) = obj.get(key) {
            match v.as_u64() {
                Some(n) if n == PROJECT_VERSION => {}
                _ => {
                    return Err(format!(
                        "versi proyek {v} tidak dikenal, versi yang didukung {PROJECT_VERSION}"
                    ))
                }
            }
        }
    }
    if !obj.contains_key("version") && !obj.contains_key("schemaVersion") {
        obj.insert(
            "version".to_string(),
            serde_json::Value::from(PROJECT_VERSION),
        );
    }
    serde_json::to_string_pretty(&value).map_err(|e| format!("gagal menulis JSON proyek: {e}"))
}

pub fn save_project(path: &Path, project_json: &str) -> Result<(), String> {
    check_project_path(path)?;
    let normalized = validate_project_json(project_json)?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("folder proyek tidak bisa dibuat: {e}"))?;
        }
    }
    write_atomic(path, normalized.as_bytes())
}

pub fn open_project(path: &Path) -> Result<String, String> {
    check_project_path(path)?;
    let meta = std::fs::metadata(path).map_err(|e| format!("proyek tidak bisa dibaca: {e}"))?;
    if meta.len() > PROJECT_MAX_BYTES as u64 {
        return Err("proyek terlalu besar, dibatasi 10 MB".to_string());
    }
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("proyek tidak bisa dibaca: {e}"))?;
    validate_project_json(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proyek_simpan_buka_dan_validasi() {
        let dir = std::env::temp_dir().join(format!("rovira-project-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("edit-saya.rovira");
        save_project(
            &path,
            r#"{"version":1,"source":"foto.jpg","recipe":{"version":1,"ops":[]}}"#,
        )
        .unwrap();
        let opened = open_project(&path).unwrap();
        let value: serde_json::Value = serde_json::from_str(&opened).unwrap();
        assert_eq!(value["version"], 1);
        assert_eq!(value["source"], "foto.jpg");

        // Tanpa versi: diisi saat simpan.
        let path2 = dir.join("tanpa-versi.rovira");
        save_project(&path2, r#"{"source":"a.png"}"#).unwrap();
        let value: serde_json::Value =
            serde_json::from_str(&open_project(&path2).unwrap()).unwrap();
        assert_eq!(value["version"], 1);

        // Versi masa depan ditolak, ekstensi salah ditolak,
        // JSON rusak ditolak.
        assert!(save_project(&dir.join("x.rovira"), r#"{"version":99}"#).is_err());
        assert!(save_project(&dir.join("x.json"), r#"{"version":1}"#).is_err());
        assert!(save_project(&dir.join("x.rovira"), "bukan json").is_err());
        assert!(save_project(&dir.join("CON.rovira"), r#"{"version":1}"#).is_err());
        assert!(open_project(&dir.join("tidak-ada.rovira")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
