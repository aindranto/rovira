//! Antre batch Rust. Satu berkas gagal tidak menghentikan semua.
//! Status per item dibaca UI lewat polling. Batal lewat flag.

use crate::pipeline::{decode_path, encode_image, extension_for, parse_format};
use crate::recipe::{apply_recipe, Recipe};
use crate::security::{safe_join, unique_path, validate_file_name, write_atomic};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Debug, Serialize)]
pub struct BatchItem {
    pub source: String,
    /// waiting | processing | done | failed | cancelled
    pub status: String,
    pub message: String,
    pub output: Option<String>,
    pub ms: Option<u128>,
}

#[derive(Default)]
pub struct BatchShared {
    pub running: bool,
    pub items: Vec<BatchItem>,
    pub total_ms: Option<u128>,
    pub report_path: Option<String>,
}

pub type SharedBatch = Arc<Mutex<BatchShared>>;

pub fn run_batch(
    sources: Vec<PathBuf>,
    out_dir: PathBuf,
    recipe: Recipe,
    format_name: String,
    quality: u8,
    cancel: Arc<AtomicBool>,
    shared: SharedBatch,
) {
    let started = Instant::now();
    {
        let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
        s.running = true;
        s.total_ms = None;
        s.report_path = None;
        s.items = sources
            .iter()
            .map(|p| BatchItem {
                source: p.to_string_lossy().to_string(),
                status: "waiting".to_string(),
                message: String::new(),
                output: None,
                ms: None,
            })
            .collect();
    }

    let format = match parse_format(&format_name) {
        Ok(f) => f,
        Err(e) => {
            finish(&shared, started, Some(e));
            return;
        }
    };
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        finish(
            &shared,
            started,
            Some(format!("folder tujuan tidak bisa dibuat: {e}")),
        );
        return;
    }

    for (i, source) in sources.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            set_item(&shared, i, "cancelled", "dibatalkan pengguna", None, None);
            continue;
        }
        set_item(&shared, i, "processing", "", None, None);
        let item_start = Instant::now();
        match process_one(source, &out_dir, &recipe, format, &format_name, quality) {
            Ok(out) => set_item(
                &shared,
                i,
                "done",
                "",
                Some(out.to_string_lossy().to_string()),
                Some(item_start.elapsed().as_millis()),
            ),
            Err(e) => set_item(
                &shared,
                i,
                "failed",
                &e,
                None,
                Some(item_start.elapsed().as_millis()),
            ),
        }
    }

    // Laporan hasil teks di folder tujuan.
    let report = build_report(&shared);
    let report_path = unique_path(&out_dir.join("laporan-batch-rovira.txt"));
    let saved = write_atomic(&report_path, report.as_bytes()).ok().map(|_| {
        report_path.to_string_lossy().to_string()
    });
    {
        let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
        s.report_path = saved;
    }
    finish(&shared, started, None);
}

fn process_one(
    source: &Path,
    out_dir: &Path,
    recipe: &Recipe,
    format: image::ImageFormat,
    format_name: &str,
    quality: u8,
) -> Result<PathBuf, String> {
    let decoded = decode_path(source)?;
    let rendered = apply_recipe(&decoded.image, recipe)?;
    let bytes = encode_image(&rendered, format_name, quality)?;
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "hasil".to_string());
    let file_name = format!("{stem}.{}", extension_for(format));
    validate_file_name(&file_name)?;
    let target = unique_path(&safe_join(out_dir, &file_name)?);
    write_atomic(&target, &bytes)?;
    Ok(target)
}

fn set_item(
    shared: &SharedBatch,
    index: usize,
    status: &str,
    message: &str,
    output: Option<String>,
    ms: Option<u128>,
) {
    let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(item) = s.items.get_mut(index) {
        item.status = status.to_string();
        item.message = message.to_string();
        item.output = output;
        item.ms = ms;
    }
}

fn finish(shared: &SharedBatch, started: Instant, error: Option<String>) {
    let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
    s.running = false;
    s.total_ms = Some(started.elapsed().as_millis());
    if let Some(e) = error {
        for item in s.items.iter_mut() {
            if item.status == "waiting" || item.status == "processing" {
                item.status = "failed".to_string();
                item.message = e.clone();
            }
        }
    }
}

fn build_report(shared: &SharedBatch) -> String {
    let s = shared.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = String::from("Laporan batch Rovira Dev (spike)\n");
    let (mut done, mut failed, mut cancelled) = (0, 0, 0);
    for item in &s.items {
        match item.status.as_str() {
            "done" => done += 1,
            "failed" => failed += 1,
            "cancelled" => cancelled += 1,
            _ => {}
        }
        out.push_str(&format!(
            "[{}] {} -> {} {}\n",
            item.status,
            item.source,
            item.output.clone().unwrap_or_default(),
            item.message
        ));
    }
    out.push_str(&format!(
        "Selesai {done}, gagal {failed}, dibatalkan {cancelled}, total {} berkas.\n",
        s.items.len()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageBuffer, Rgba};

    #[test]
    fn batch_satu_rusak_tidak_hentikan_semua() {
        let base = std::env::temp_dir().join(format!("rovira-batch-{}", std::process::id()));
        let src = base.join("sumber");
        let out = base.join("tujuan");
        std::fs::create_dir_all(&src).unwrap();
        let mut buf = ImageBuffer::new(32, 24);
        for p in buf.pixels_mut() {
            *p = Rgba([10, 120, 200, 255]);
        }
        let good = src.join("baik.png");
        DynamicImage::ImageRgba8(buf).save(&good).unwrap();
        let bad = src.join("rusak.jpg");
        std::fs::write(&bad, b"bukan jpeg").unwrap();
        // Nama sama untuk uji tabrakan nomor.
        let good2 = src.join("baik.jpg");
        std::fs::copy(&good, &good2).unwrap();

        let shared: SharedBatch = Arc::new(Mutex::new(BatchShared::default()));
        run_batch(
            vec![good, bad, good2],
            out.clone(),
            Recipe::default(),
            "png".to_string(),
            90,
            Arc::new(AtomicBool::new(false)),
            shared.clone(),
        );
        let s = shared.lock().unwrap();
        let statuses: Vec<&str> = s.items.iter().map(|i| i.status.as_str()).collect();
        assert_eq!(statuses, vec!["done", "failed", "done"]);
        assert!(out.join("baik.png").exists());
        assert!(out.join("baik (1).png").exists());
        assert!(s.report_path.is_some());
        drop(s);
        let _ = std::fs::remove_dir_all(&base);
    }
}
