//! Antre batch Rust. Satu berkas gagal tidak menghentikan semua.
//! Status per item dibaca UI lewat polling. Batal lewat flag.

use crate::pipeline::{
    decode_path, encode_with_icc, extension_for, format_note, parse_format, resize_max_side,
    scaled_data_url, PROXY_LONG_SIDE,
};
use crate::recipe::{apply_recipe, Recipe};
use crate::security::{safe_join, unique_path, validate_file_name, write_atomic};
use image::{DynamicImage, GenericImageView};
use serde::{Deserialize, Serialize};

/// Langkah batch yang dapat dimatikan UI. Hilang berarti aktif.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BatchSteps {
    pub resize: Option<bool>,
    pub format: Option<bool>,
    pub rename: Option<bool>,
    pub watermark: Option<bool>,
}

impl BatchSteps {
    fn on(value: Option<bool>) -> bool {
        value.unwrap_or(true)
    }
    pub fn resize_on(&self) -> bool {
        Self::on(self.resize)
    }
    pub fn format_on(&self) -> bool {
        Self::on(self.format)
    }
    pub fn rename_on(&self) -> bool {
        Self::on(self.rename)
    }
    pub fn watermark_on(&self) -> bool {
        Self::on(self.watermark)
    }
}

/// Opsi batch 0.2.0. Semua opsional supaya UI lama tetap jalan.
/// Preset ditangani UI dengan mengisi opsi dan resep ini.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BatchOptions {
    /// Pola nama, mis. "{name}-{n:03}". Token {name}, {n},
    /// {n:03} dan lebar nol lain. Tanpa pola: nama asli.
    pub rename_pattern: Option<String>,
    pub watermark_text: Option<String>,
    /// 0..1, atau persen 0..100 bila di atas 1. Bawaan 0,8.
    pub watermark_opacity: Option<f32>,
    /// Sisi terpanjang maksimum hasil. Hanya mengecilkan.
    pub resize_max_side: Option<u32>,
    pub steps: Option<BatchSteps>,
    /// Salin byte apa adanya (rename murni): tanpa decode/encode,
    /// resep/resize/watermark/format diabaikan, metadata utuh.
    #[serde(default, alias = "copy_only")]
    pub copy_only: bool,
    /// Format tujuan untuk pratinjau batch (batch_preview tidak
    /// punya parameter format sendiri). Kosong: format sumber.
    #[serde(default)]
    pub format: Option<String>,
    /// Kualitas encode untuk pratinjau batch. Bawaan 90.
    #[serde(default)]
    pub quality: Option<u8>,
}

impl BatchOptions {
    fn steps(&self) -> BatchSteps {
        self.steps.clone().unwrap_or_default()
    }
}

/// Terapkan pola rename. n mulai dari 1.
pub fn apply_rename_pattern(pattern: &str, stem: &str, n: usize) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('}') else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let token = &rest[start + 1..start + end];
        if token == "name" {
            out.push_str(stem);
        } else if token == "n" {
            out.push_str(&n.to_string());
        } else if let Some(width) = token
            .strip_prefix("n:0")
            .and_then(|w| w.parse::<usize>().ok())
        {
            out.push_str(&format!("{n:0width$}", width = width.min(10)));
        } else {
            // Token tidak dikenal dibiarkan apa adanya.
            out.push_str(&rest[start..=start + end]);
        }
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    out
}

/// Bersihkan hasil pola menjadi nama berkas polos yang aman.
fn sanitize_stem(raw: &str, fallback: &str) -> String {
    let mut cleaned: String = raw
        .chars()
        .map(|c| {
            if "/\\:*?\"<>|".contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    // Pola yang ikut menulis ekstensi gambar tidak digandakan.
    if let Some(i) = cleaned.rfind('.') {
        let ext = cleaned[i + 1..].to_ascii_lowercase();
        if ["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff", "gif"].contains(&ext.as_str()) {
            cleaned.truncate(i);
        }
    }
    let cleaned = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        fallback.to_string()
    } else {
        cleaned
    }
}

/// Watermark teks bitmap pojok bawah kanan, putih berbayang gelap
/// supaya terbaca di foto terang dan gelap.
pub fn apply_watermark(img: DynamicImage, text: &str, opacity: f32) -> DynamicImage {
    let text = text.trim();
    if text.is_empty() {
        return img;
    }
    let opacity = if opacity > 1.0 {
        (opacity / 100.0).clamp(0.0, 1.0)
    } else {
        opacity.clamp(0.0, 1.0)
    };
    if opacity <= 0.0 {
        return img;
    }
    let (w, h) = img.dimensions();
    let scale = (w / 240).clamp(1, 8);
    let pad = 8 * scale;
    let shown = crate::draw::truncate_to_width(text, scale, w.saturating_sub(pad * 2).max(6));
    if shown.is_empty() {
        return img;
    }
    let (text_w, text_h) = crate::draw::text_size(&shown, scale);
    let x = (w as i32 - pad as i32 - text_w as i32).max(0);
    let y = (h as i32 - pad as i32 - text_h as i32).max(0);
    let mut rgba = img.to_rgba8();
    crate::draw::draw_text(
        &mut rgba,
        x + scale as i32,
        y + scale as i32,
        scale,
        [0, 0, 0, 255],
        opacity * 0.7,
        &shown,
    );
    crate::draw::draw_text(
        &mut rgba,
        x,
        y,
        scale,
        [255, 255, 255, 255],
        opacity,
        &shown,
    );
    DynamicImage::ImageRgba8(rgba)
}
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
    recipe: Option<Recipe>,
    format_name: String,
    quality: u8,
    options: BatchOptions,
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
        match process_one(
            source,
            &out_dir,
            recipe.as_ref(),
            format,
            &format_name,
            quality,
            &options,
            i + 1,
        ) {
            Ok((out, note)) => set_item(
                &shared,
                i,
                "done",
                &note,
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
    let saved = write_atomic(&report_path, report.as_bytes())
        .ok()
        .map(|_| report_path.to_string_lossy().to_string());
    {
        let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
        s.report_path = saved;
    }
    finish(&shared, started, None);
}

#[allow(clippy::too_many_arguments)]
fn process_one(
    source: &Path,
    out_dir: &Path,
    recipe: Option<&Recipe>,
    format: image::ImageFormat,
    format_name: &str,
    quality: u8,
    options: &BatchOptions,
    index: usize,
) -> Result<(PathBuf, String), String> {
    let steps = options.steps();
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "hasil".to_string());
    let stem = if steps.rename_on() {
        match options.rename_pattern.as_deref() {
            Some(pattern) if !pattern.trim().is_empty() => {
                sanitize_stem(&apply_rename_pattern(pattern, &stem, index), &stem)
            }
            _ => stem,
        }
    } else {
        stem
    };

    // Rename murni: salin byte apa adanya. Tanpa decode/encode,
    // mutu dan metadata (termasuk EXIF) utuh. Ekstensi asli
    // dipertahankan persis, termasuk huruf besar/kecilnya.
    if options.copy_only {
        let bytes = std::fs::read(source)
            .map_err(|e| format!("tidak bisa membaca berkas sumber: {e}"))?;
        let ext = source
            .extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default();
        let file_name = if ext.is_empty() {
            stem.clone()
        } else {
            format!("{stem}.{ext}")
        };
        validate_file_name(&file_name)?;
        let target = unique_path(&safe_join(out_dir, &file_name)?);
        write_atomic(&target, &bytes)?;
        return Ok((
            target,
            "salin byte apa adanya (rename murni), tanpa decode/encode; metadata utuh"
                .to_string(),
        ));
    }

    let decoded = decode_path(source)?;
    // Resep hanya bila UI mengirimnya (saklar resep menyala).
    // None berarti batch tanpa resep Editor sama sekali.
    let mut rendered = match recipe {
        Some(recipe) if !recipe.ops.is_empty() => apply_recipe(&decoded.image, recipe)?,
        _ => decoded.image.clone(),
    };
    if steps.resize_on() {
        if let Some(max_side) = options.resize_max_side {
            if max_side > 0 {
                rendered = resize_max_side(&rendered, max_side);
            }
        }
    }
    if steps.watermark_on() {
        if let Some(text) = options.watermark_text.as_deref() {
            rendered = apply_watermark(rendered, text, options.watermark_opacity.unwrap_or(0.8));
        }
    }
    // Langkah format mati: format sumber dipertahankan.
    let (effective_format, effective_name) = if steps.format_on() {
        (format, format_name.to_string())
    } else {
        (parse_format(&decoded.format)?, decoded.format.clone())
    };
    // Profil ICC hanya disalin ke format yang sama dengan sumber.
    let icc = if effective_name == decoded.format {
        decoded.icc_profile.as_deref()
    } else {
        None
    };
    let (bytes, icc_copied) = encode_with_icc(&rendered, &effective_name, quality, icc)?;
    let file_name = format!("{stem}.{}", extension_for(effective_format));
    validate_file_name(&file_name)?;
    let target = unique_path(&safe_join(out_dir, &file_name)?);
    // Sumber tidak pernah ditimpa: unique_path sudah memberi nomor
    // bila target sama dengan berkas yang ada, termasuk sumber.
    write_atomic(&target, &bytes)?;
    let mut notes: Vec<String> = Vec::new();
    if let Some(note) = format_note(&effective_name) {
        notes.push(note.to_string());
    }
    if icc_copied {
        notes.push("profil ICC sumber disalin".to_string());
    }
    Ok((target, notes.join(" ")))
}

/// Hasil pratinjau satu berkas batch: langkah batch sungguhan
/// dirender (resep bila ada, resize, watermark, format) tanpa
/// mengubah dokumen Editor.
#[derive(Clone, Debug, Serialize)]
pub struct BatchPreview {
    pub data_url: String,
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub note: String,
}

/// Render pratinjau batch untuk satu berkas. Format tujuan dari
/// options.format (kosong: format sumber), kualitas dari
/// options.quality (bawaan 90). copy_only: pratinjau gambar asli
/// ter-orientasi dan catatan salin byte.
pub fn batch_preview(
    path: &Path,
    options: &BatchOptions,
    recipe: Option<&Recipe>,
) -> Result<BatchPreview, String> {
    let steps = options.steps();
    let decoded = decode_path(path)?;
    let (src_w, src_h) = decoded.image.dimensions();
    if options.copy_only {
        let (data_url, _, _) = scaled_data_url(&decoded.image, PROXY_LONG_SIDE)?;
        return Ok(BatchPreview {
            data_url,
            width: src_w,
            height: src_h,
            format: decoded.format.clone(),
            note: "Rename murni: berkas disalin byte apa adanya tanpa decode/encode,                    mutu dan metadata utuh. Pratinjau adalah gambar asli yang sudah                    ditegakkan orientasinya."
                .to_string(),
        });
    }
    let mut notes: Vec<String> = Vec::new();
    let mut rendered = match recipe {
        Some(recipe) if !recipe.ops.is_empty() => {
            notes.push(format!("resep Editor {} operasi", recipe.ops.len()));
            apply_recipe(&decoded.image, recipe)?
        }
        _ => {
            notes.push("tanpa resep Editor".to_string());
            decoded.image.clone()
        }
    };
    if steps.resize_on() {
        if let Some(max_side) = options.resize_max_side {
            if max_side > 0 {
                rendered = resize_max_side(&rendered, max_side);
                notes.push(format!("resize sisi maks {max_side}"));
            }
        }
    }
    if steps.watermark_on() {
        if let Some(text) = options.watermark_text.as_deref() {
            if !text.trim().is_empty() {
                rendered = apply_watermark(
                    rendered,
                    text,
                    options.watermark_opacity.unwrap_or(0.8),
                );
                notes.push("watermark teks".to_string());
            }
        }
    }
    let effective_name = if steps.format_on() {
        match options.format.as_deref() {
            Some(name) if !name.trim().is_empty() => {
                parse_format(name)?;
                name.to_ascii_lowercase()
            }
            _ => decoded.format.clone(),
        }
    } else {
        decoded.format.clone()
    };
    if let Some(note) = format_note(&effective_name) {
        notes.push(note.to_string());
    }
    if let Some(quality) = options.quality {
        notes.push(format!("kualitas {quality}"));
    }
    if effective_name == decoded.format && decoded.icc_profile.is_some() {
        notes.push("profil ICC sumber akan disalin".to_string());
    }
    let (width, height) = rendered.dimensions();
    let (data_url, _, _) = scaled_data_url(&rendered, PROXY_LONG_SIDE)?;
    Ok(BatchPreview {
        data_url,
        width,
        height,
        format: effective_name,
        note: format!("Pratinjau langkah batch: {}.", notes.join(", ")),
    })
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
    let mut out = String::from("Laporan batch Rovira Dev\n");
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
            Some(Recipe::default()),
            "png".to_string(),
            90,
            BatchOptions::default(),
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

    #[test]
    fn pola_rename_dan_watermark() {
        assert_eq!(apply_rename_pattern("{name}-{n:03}", "foto", 7), "foto-007");
        assert_eq!(apply_rename_pattern("produk-{n}", "foto", 12), "produk-12");
        assert_eq!(apply_rename_pattern("{name}", "foto", 1), "foto");
        assert_eq!(sanitize_stem("../jahat", "aman"), ".._jahat");
        assert_eq!(sanitize_stem("nama.png", "aman"), "nama");

        let base =
            DynamicImage::ImageRgba8(ImageBuffer::from_pixel(240, 120, Rgba([30, 30, 30, 255])));
        let marked = apply_watermark(base.clone(), "ROVIRA", 0.9).to_rgba8();
        let plain = base.to_rgba8();
        assert_ne!(marked.as_raw(), plain.as_raw());
        // Watermark di pojok bawah kanan: piksel terang di sana.
        let corner_bright = (80..120)
            .flat_map(|y| (120..240).map(move |x| (x, y)))
            .any(|(x, y)| marked.get_pixel(x, y)[0] > 150);
        assert!(corner_bright);
    }

    #[test]
    fn batch_options_rename_resize_watermark() {
        // Opsi camelCase sebagian, gaya invoke UI baru.
        let options: BatchOptions = serde_json::from_value(serde_json::json!({
            "renamePattern": "produk-{n:03}",
            "watermarkText": "TOKO",
            "watermarkOpacity": 80,
            "resizeMaxSide": 40,
            "steps": {"resize": true, "format": true, "rename": true, "watermark": true}
        }))
        .unwrap();

        let base = std::env::temp_dir().join(format!("rovira-batch-opt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("sumber");
        let out = base.join("tujuan");
        std::fs::create_dir_all(&src).unwrap();
        let img =
            DynamicImage::ImageRgba8(ImageBuffer::from_pixel(80, 60, Rgba([200, 200, 200, 255])));
        let a = src.join("satu.png");
        let b = src.join("dua.png");
        img.save(&a).unwrap();
        img.save(&b).unwrap();

        let shared: SharedBatch = Arc::new(Mutex::new(BatchShared::default()));
        run_batch(
            vec![a, b],
            out.clone(),
            Some(Recipe::default()),
            "png".to_string(),
            90,
            options,
            Arc::new(AtomicBool::new(false)),
            shared.clone(),
        );
        let first = out.join("produk-001.png");
        assert!(first.exists());
        assert!(out.join("produk-002.png").exists());
        let decoded = decode_path(&first).unwrap();
        assert_eq!(decoded.image.dimensions(), (40, 30));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn copy_only_salin_byte_persis_tanpa_decode() {
        let base = std::env::temp_dir().join(format!("rovira-batch-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("sumber");
        let out = base.join("tujuan");
        std::fs::create_dir_all(&src).unwrap();
        // Byte bukan gambar valid: rename murni tetap menyalin,
        // membuktikan tidak ada decode/encode di jalur ini.
        let payload: Vec<u8> = (0..5000u32).map(|i| (i % 253) as u8).collect();
        let a = src.join("Foto A.JPG");
        std::fs::write(&a, &payload).unwrap();
        let options: BatchOptions = serde_json::from_value(serde_json::json!({
            "renamePattern": "produk-{n:03}",
            "copyOnly": true
        }))
        .unwrap();
        assert!(options.copy_only);
        let shared: SharedBatch = Arc::new(Mutex::new(BatchShared::default()));
        run_batch(
            vec![a],
            out.clone(),
            None,
            "png".to_string(),
            10,
            options,
            Arc::new(AtomicBool::new(false)),
            shared.clone(),
        );
        let copied = out.join("produk-001.JPG");
        assert!(copied.exists(), "ekstensi asli dipertahankan");
        assert_eq!(std::fs::read(&copied).unwrap(), payload, "byte harus persis");
        let s = shared.lock().unwrap();
        assert_eq!(s.items[0].status, "done");
        assert!(s.items[0].message.contains("salin byte"));
        drop(s);
        // copy_only bawaan mati dan alias snake_case terbaca.
        let plain: BatchOptions = serde_json::from_value(serde_json::json!({})).unwrap();
        assert!(!plain.copy_only);
        let alias: BatchOptions =
            serde_json::from_value(serde_json::json!({"copy_only": true})).unwrap();
        assert!(alias.copy_only);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn batch_tanpa_resep_dan_pratinjau_sungguhan() {
        let base = std::env::temp_dir().join(format!("rovira-batch-prev-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("sumber");
        let out = base.join("tujuan");
        std::fs::create_dir_all(&src).unwrap();
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(
            80,
            60,
            Rgba([200, 40, 40, 255]),
        ));
        let a = src.join("satu.png");
        img.save(&a).unwrap();

        // Pratinjau: resize + watermark + format webp terlihat di
        // dimensi dan catatan, tanpa menyentuh dokumen mana pun.
        let options: BatchOptions = serde_json::from_value(serde_json::json!({
            "resizeMaxSide": 40,
            "watermarkText": "TOKO",
            "format": "webp",
            "quality": 85
        }))
        .unwrap();
        let preview = batch_preview(&a, &options, None).unwrap();
        assert_eq!((preview.width, preview.height), (40, 30));
        assert_eq!(preview.format, "webp");
        assert!(preview.data_url.starts_with("data:image/"));
        assert!(preview.note.contains("tanpa resep Editor"));
        assert!(preview.note.contains("watermark"));
        assert!(preview.note.contains("lossless"));

        // Pratinjau copy_only: dimensi asli, catatan salin byte.
        let copy_options: BatchOptions =
            serde_json::from_value(serde_json::json!({"copyOnly": true})).unwrap();
        let preview = batch_preview(&a, &copy_options, None).unwrap();
        assert_eq!((preview.width, preview.height), (80, 60));
        assert_eq!(preview.format, "png");
        assert!(preview.note.contains("byte apa adanya"));

        // Batch recipe None: warna asli utuh. Recipe grayscale
        // 100: hasil abu-abu. Membuktikan saklar resep bekerja.
        let shared: SharedBatch = Arc::new(Mutex::new(BatchShared::default()));
        run_batch(
            vec![a.clone()],
            out.clone(),
            None,
            "png".to_string(),
            90,
            BatchOptions::default(),
            Arc::new(AtomicBool::new(false)),
            shared.clone(),
        );
        let plain = decode_path(&out.join("satu.png")).unwrap().image.to_rgba8();
        assert_eq!(plain.get_pixel(0, 0).0, [200, 40, 40, 255]);

        let gray_recipe: Recipe = serde_json::from_value(serde_json::json!({
            "version": 1,
            "ops": [{"type": "effect", "kind": "grayscale", "amount": 100}]
        }))
        .unwrap();
        let out2 = base.join("tujuan2");
        let shared2: SharedBatch = Arc::new(Mutex::new(BatchShared::default()));
        run_batch(
            vec![a],
            out2.clone(),
            Some(gray_recipe),
            "png".to_string(),
            90,
            BatchOptions::default(),
            Arc::new(AtomicBool::new(false)),
            shared2,
        );
        let gray = decode_path(&out2.join("satu.png")).unwrap().image.to_rgba8();
        let px = gray.get_pixel(0, 0);
        assert_eq!(px[0], px[1]);
        assert_eq!(px[1], px[2]);
        let _ = std::fs::remove_dir_all(&base);
    }
}
