//! Gabung (Combine) dan Belah (Split).
//! Tata letak dihitung dari dimensi header dulu, jadi pratinjau
//! hasil raksasa dapat dirender kecil tanpa alokasi penuh.

use crate::pipeline::{
    check_limits, decode_path, dimensions_path, encode_image, encode_with_icc, extension_for,
    flatten_to_color, format_note, parse_format, scaled_data_url, PROXY_LONG_SIDE,
};
use crate::security::{safe_join, unique_path, validate_file_name, write_atomic};
use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct CombinePreview {
    pub proxy: String,
    pub width: u32,
    pub height: u32,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SplitPiece {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub name: String,
}

#[derive(Serialize)]
pub struct SplitPreview {
    pub proxy: String,
    pub width: u32,
    pub height: u32,
    pub pieces: Vec<SplitPiece>,
}

#[derive(Serialize)]
pub struct SplitExport {
    pub files: Vec<String>,
    pub count: usize,
    pub report: String,
}

struct Cell {
    x: u64,
    y: u64,
    w: u32,
    h: u32,
}

struct Layout {
    cells: Vec<Cell>,
    total_w: u64,
    total_h: u64,
    label_h: u32,
    label_scale: u32,
}

fn label_scale(widest: u32) -> u32 {
    (widest / 160).clamp(1, 6)
}

fn compute_layout(
    dims: &[(u32, u32)],
    mode: &str,
    cols: u32,
    gap: u32,
    label: bool,
) -> Result<Layout, String> {
    let n = dims.len();
    let widest = dims.iter().map(|d| d.0).max().unwrap_or(0);
    let scale = label_scale(widest);
    let label_h = if label { 13 * scale } else { 0 };
    let gap = gap as u64;
    let mut cells = Vec::with_capacity(n);
    let (total_w, total_h) = match mode {
        "vertical" => {
            let cell_w = widest;
            let mut y = 0u64;
            for (i, &(w, h)) in dims.iter().enumerate() {
                cells.push(Cell {
                    x: ((cell_w - w) / 2) as u64,
                    y,
                    w,
                    h,
                });
                y += h as u64 + label_h as u64;
                if i + 1 < n {
                    y += gap;
                }
            }
            (cell_w as u64, y)
        }
        "horizontal" => {
            let cell_h = dims.iter().map(|d| d.1).max().unwrap_or(0);
            let mut x = 0u64;
            for (i, &(w, h)) in dims.iter().enumerate() {
                cells.push(Cell {
                    x,
                    y: ((cell_h - h) / 2) as u64,
                    w,
                    h,
                });
                x += w as u64;
                if i + 1 < n {
                    x += gap;
                }
            }
            (x, cell_h as u64 + label_h as u64)
        }
        "grid" => {
            let cols = if cols == 0 {
                (n as f64).sqrt().ceil() as u32
            } else {
                cols
            }
            .clamp(1, n.max(1) as u32);
            let rows = (n as u32).div_ceil(cols);
            let cell_w = widest;
            let cell_h = dims.iter().map(|d| d.1).max().unwrap_or(0);
            for (i, &(w, h)) in dims.iter().enumerate() {
                let col = (i as u32 % cols) as u64;
                let row = (i as u32 / cols) as u64;
                cells.push(Cell {
                    x: col * (cell_w as u64 + gap) + ((cell_w - w) / 2) as u64,
                    y: row * (cell_h as u64 + label_h as u64 + gap) + ((cell_h - h) / 2) as u64,
                    w,
                    h,
                });
            }
            let total_w = cols as u64 * cell_w as u64 + (cols as u64 - 1) * gap;
            let total_h = rows as u64 * (cell_h as u64 + label_h as u64) + (rows as u64 - 1) * gap;
            (total_w, total_h)
        }
        other => return Err(format!("mode gabung {other} tidak dikenal")),
    };
    Ok(Layout {
        cells,
        total_w,
        total_h,
        label_h,
        label_scale: scale,
    })
}

fn combine_warning(total_w: u64, total_h: u64) -> Option<String> {
    let pixels = total_w.saturating_mul(total_h);
    if total_w > 20_000 || total_h > 20_000 || pixels > 100_000_000 {
        Some(format!(
            "hasil gabung sangat besar: {total_w}x{total_h} piksel ({} megapiksel). Ekspor dapat lambat dan memakan memori besar.",
            pixels / 1_000_000
        ))
    } else {
        None
    }
}

/// Render gabungan. max_side Some untuk pratinjau: tiap gambar
/// dikecilkan dulu mengikuti skala hasil, kanvas tidak pernah
/// sebesar hasil akhir. Mengembalikan gambar, dimensi hasil
/// akhir, dan peringatan ukuran bila ada.
pub fn combine_render(
    paths: &[PathBuf],
    mode: &str,
    cols: u32,
    gap: u32,
    bg: [u8; 4],
    label: bool,
    max_side: Option<u32>,
) -> Result<(DynamicImage, u32, u32, Option<String>), String> {
    if paths.is_empty() {
        return Err("daftar gabung kosong".to_string());
    }
    if paths.len() > 500 {
        return Err("gabung dibatasi 500 gambar".to_string());
    }
    if gap > 10_000 {
        return Err("jarak gabung dibatasi 10000 piksel".to_string());
    }
    let mut dims = Vec::with_capacity(paths.len());
    let mut names = Vec::with_capacity(paths.len());
    for path in paths {
        let (w, h, _) = dimensions_path(path)?;
        dims.push((w, h));
        names.push(
            path.file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default(),
        );
    }
    let full = compute_layout(&dims, mode, cols, gap, label)?;
    let warning = combine_warning(full.total_w, full.total_h);
    if max_side.is_none() {
        if full.total_w > u32::MAX as u64 || full.total_h > u32::MAX as u64 {
            return Err("hasil gabung terlalu besar".to_string());
        }
        check_limits(full.total_w as u32, full.total_h as u32)?;
    }

    // Skala render: 1 untuk ekspor, mengecil untuk pratinjau.
    let scale = match max_side {
        Some(limit) => {
            let long = full.total_w.max(full.total_h) as f64;
            if long > limit as f64 {
                limit as f64 / long
            } else {
                1.0
            }
        }
        None => 1.0,
    };
    let render_dims: Vec<(u32, u32)> = dims
        .iter()
        .map(|&(w, h)| {
            (
                ((w as f64 * scale).round() as u32).max(1),
                ((h as f64 * scale).round() as u32).max(1),
            )
        })
        .collect();
    let render_gap = (gap as f64 * scale).round() as u32;
    let layout = compute_layout(&render_dims, mode, cols, render_gap, label)?;
    let canvas_w = u32::try_from(layout.total_w).map_err(|_| "hasil gabung terlalu besar")?;
    let canvas_h = u32::try_from(layout.total_h).map_err(|_| "hasil gabung terlalu besar")?;
    check_limits(canvas_w, canvas_h)?;

    let mut canvas = ImageBuffer::from_pixel(canvas_w, canvas_h, Rgba(bg));
    let text_color = {
        let luma = 0.299 * bg[0] as f32 + 0.587 * bg[1] as f32 + 0.114 * bg[2] as f32;
        if luma > 140.0 {
            [20, 20, 20, 255]
        } else {
            [240, 240, 240, 255]
        }
    };
    for (i, path) in paths.iter().enumerate() {
        let cell = &layout.cells[i];
        let decoded = decode_path(path)?;
        let img = if decoded.image.dimensions() == (cell.w, cell.h) {
            decoded.image
        } else {
            decoded
                .image
                .resize_exact(cell.w, cell.h, image::imageops::FilterType::Triangle)
        };
        let rgba = img.to_rgba8();
        for (px, py, p) in rgba.enumerate_pixels() {
            crate::draw::blend_pixel(
                &mut canvas,
                cell.x as i32 + px as i32,
                cell.y as i32 + py as i32,
                p.0,
                1.0,
            );
        }
        if label && layout.label_h > 0 {
            let scale_font = layout.label_scale;
            let pad = 3 * scale_font;
            let text = crate::draw::truncate_to_width(
                &names[i],
                scale_font,
                cell.w.saturating_sub(pad * 2).max(6 * scale_font),
            );
            let (text_w, _) = crate::draw::text_size(&text, scale_font);
            let text_x = cell.x as i32 + ((cell.w.saturating_sub(text_w)) / 2) as i32;
            let text_y = cell.y as i32 + cell.h as i32 + pad as i32;
            crate::draw::draw_text(
                &mut canvas,
                text_x,
                text_y,
                scale_font,
                text_color,
                1.0,
                &text,
            );
        }
    }
    Ok((
        DynamicImage::ImageRgba8(canvas),
        full.total_w.min(u32::MAX as u64) as u32,
        full.total_h.min(u32::MAX as u64) as u32,
        warning,
    ))
}

pub fn combine_preview(
    paths: &[PathBuf],
    mode: &str,
    cols: u32,
    gap: u32,
    bg: [u8; 4],
    label: bool,
) -> Result<CombinePreview, String> {
    let (img, width, height, warning) =
        combine_render(paths, mode, cols, gap, bg, label, Some(PROXY_LONG_SIDE))?;
    let (proxy, _, _) = scaled_data_url(&img, PROXY_LONG_SIDE)?;
    Ok(CombinePreview {
        proxy,
        width,
        height,
        warning,
    })
}

/// Segmen satu sumbu: sisa piksel dibagi ke segmen awal, jarak
/// antar segmen dilewati.
fn segments(total: u32, count: u32, gap: u32) -> Result<Vec<(u32, u32)>, String> {
    let gaps = gap.saturating_mul(count.saturating_sub(1));
    if gaps >= total {
        return Err("jarak potong lebih besar dari gambar".to_string());
    }
    let avail = total - gaps;
    if avail < count {
        return Err("potongan lebih banyak dari piksel gambar".to_string());
    }
    let base = avail / count;
    let rem = avail % count;
    let mut out = Vec::with_capacity(count as usize);
    let mut pos = 0u32;
    for i in 0..count {
        let len = base + if i < rem { 1 } else { 0 };
        out.push((pos, len));
        pos += len + gap;
    }
    Ok(out)
}

/// Hitung potongan belah. overlap memperluas tiap potongan ke
/// semua sisi, dijepit tepi gambar.
pub fn split_pieces(
    width: u32,
    height: u32,
    rows: u32,
    cols: u32,
    gap: u32,
    overlap: u32,
    stem: &str,
) -> Result<Vec<SplitPiece>, String> {
    if rows == 0 || cols == 0 || rows > 200 || cols > 200 {
        return Err("baris dan kolom belah harus 1..200".to_string());
    }
    if rows.saturating_mul(cols) > 10_000 {
        return Err("potongan belah dibatasi 10000".to_string());
    }
    if overlap > 10_000 {
        return Err("tumpang tindih dibatasi 10000 piksel".to_string());
    }
    let xs = segments(width, cols, gap)?;
    let ys = segments(height, rows, gap)?;
    let mut pieces = Vec::with_capacity((rows * cols) as usize);
    let mut index = 0u32;
    for &(y, h) in &ys {
        for &(x, w) in &xs {
            index += 1;
            let x0 = x.saturating_sub(overlap);
            let y0 = y.saturating_sub(overlap);
            let x1 = (x + w + overlap).min(width);
            let y1 = (y + h + overlap).min(height);
            pieces.push(SplitPiece {
                x: x0,
                y: y0,
                w: x1 - x0,
                h: y1 - y0,
                name: format!("{stem}_{index:03}"),
            });
        }
    }
    Ok(pieces)
}

fn stem_of(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "hasil".to_string())
}

pub fn split_preview(
    path: &Path,
    rows: u32,
    cols: u32,
    gap: u32,
    overlap: u32,
) -> Result<SplitPreview, String> {
    let decoded = decode_path(path)?;
    let (width, height) = decoded.image.dimensions();
    let pieces = split_pieces(width, height, rows, cols, gap, overlap, &stem_of(path))?;
    // Proxy bergaris petak merah.
    let proxy_img = crate::pipeline::resize_max_side(&decoded.image, PROXY_LONG_SIDE);
    let (pw, ph) = proxy_img.dimensions();
    let mut rgba = proxy_img.to_rgba8();
    let sx = pw as f64 / width as f64;
    let sy = ph as f64 / height as f64;
    let line = [230, 40, 40, 255];
    for piece in &pieces {
        let x0 = (piece.x as f64 * sx).round() as i32;
        let y0 = (piece.y as f64 * sy).round() as i32;
        let x1 = (((piece.x + piece.w) as f64 * sx).round() as i32 - 1).max(x0);
        let y1 = (((piece.y + piece.h) as f64 * sy).round() as i32 - 1).max(y0);
        for x in x0..=x1 {
            crate::draw::blend_pixel(&mut rgba, x, y0, line, 1.0);
            crate::draw::blend_pixel(&mut rgba, x, y1, line, 1.0);
        }
        for y in y0..=y1 {
            crate::draw::blend_pixel(&mut rgba, x0, y, line, 1.0);
            crate::draw::blend_pixel(&mut rgba, x1, y, line, 1.0);
        }
    }
    let (proxy, _, _) = scaled_data_url(&DynamicImage::ImageRgba8(rgba), PROXY_LONG_SIDE)?;
    Ok(SplitPreview {
        proxy,
        width,
        height,
        pieces,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn split_export(
    path: &Path,
    rows: u32,
    cols: u32,
    gap: u32,
    overlap: u32,
    out_dir: &Path,
    base_name: &str,
    format_name: &str,
    quality: u8,
) -> Result<SplitExport, String> {
    let format = parse_format(format_name)?;
    let decoded = decode_path(path)?;
    let (width, height) = decoded.image.dimensions();
    let stem = match base_name.rfind('.') {
        Some(i) if i > 0 => base_name[..i].to_string(),
        _ => base_name.to_string(),
    };
    let stem = if stem.trim().is_empty() {
        stem_of(path)
    } else {
        stem
    };
    let pieces = split_pieces(width, height, rows, cols, gap, overlap, &stem)?;
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("folder tujuan tidak bisa dibuat: {e}"))?;
    let mut files = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for piece in &pieces {
        let result = (|| -> Result<PathBuf, String> {
            let crop = decoded.image.crop_imm(piece.x, piece.y, piece.w, piece.h);
            // ICC hanya ke format yang sama dengan sumber.
            let icc = if format_name.eq_ignore_ascii_case(&decoded.format) {
                decoded.icc_profile.as_deref()
            } else {
                None
            };
            let (bytes, _) = encode_with_icc(&crop, format_name, quality, icc)?;
            let file_name = format!("{}.{}", piece.name, extension_for(format));
            validate_file_name(&file_name)?;
            let target = unique_path(&safe_join(out_dir, &file_name)?);
            write_atomic(&target, &bytes)?;
            Ok(target)
        })();
        match result {
            Ok(target) => files.push(target.to_string_lossy().to_string()),
            Err(e) => failures.push(format!("{}: {e}", piece.name)),
        }
    }
    let mut report = format!(
        "Belah {} {width}x{height} menjadi {} potongan ({rows} baris x {cols} kolom, jarak {gap}, tumpang tindih {overlap}). Berhasil {}, gagal {}.",
        path.display(),
        pieces.len(),
        files.len(),
        failures.len()
    );
    for failure in &failures {
        report.push('\n');
        report.push_str(failure);
    }
    if let Some(note) = format_note(format_name) {
        report.push(' ');
        report.push_str(note);
    }
    if files.is_empty() {
        return Err(report);
    }
    Ok(SplitExport {
        count: files.len(),
        files,
        report,
    })
}


/// Pratinjau tata letak (kolase). `proxy` dan `data_url` berisi
/// data URL yang sama; dua nama dipertahankan supaya UI lama
/// (proxy) dan kontrak baru (data_url) sama-sama terbaca.
#[derive(Serialize)]
pub struct LayoutPreview {
    pub data_url: String,
    pub proxy: String,
    pub width: u32,
    pub height: u32,
    pub warning: Option<String>,
}

/// Laporan hasil ekspor tata letak (kolase/GIF).
#[derive(Serialize)]
pub struct LayoutReport {
    pub path: Option<String>,
    pub files: Vec<String>,
    pub count: usize,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub note: String,
    pub report: String,
}

fn median(values: &mut [u32]) -> u32 {
    values.sort_unstable();
    values[values.len() / 2]
}

/// Potong tengah gambar ke rasio sel lalu resize persis ke sel.
fn crop_center_to_cell(img: &DynamicImage, cell_w: u32, cell_h: u32) -> DynamicImage {
    let (w, h) = img.dimensions();
    let aspect = cell_w as f64 / cell_h as f64;
    let (crop_w, crop_h) = if (w as f64 / h as f64) > aspect {
        (((h as f64 * aspect).round() as u32).clamp(1, w), h)
    } else {
        (w, ((w as f64 / aspect).round() as u32).clamp(1, h))
    };
    let x = (w - crop_w) / 2;
    let y = (h - crop_h) / 2;
    img.crop_imm(x, y, crop_w, crop_h)
        .resize_exact(cell_w, cell_h, image::imageops::FilterType::Triangle)
}

/// Render kolase grid: sel seragam (median lebar/tinggi sumber),
/// tiap foto dipotong tengah ke rasio sel. cols 0 berarti otomatis
/// mendekati bujur sangkar. max_side Some untuk pratinjau kecil.
pub fn collage_render(
    paths: &[PathBuf],
    cols: u32,
    gap: u32,
    bg: [u8; 4],
    max_side: Option<u32>,
) -> Result<(DynamicImage, u32, u32, Option<String>), String> {
    if paths.is_empty() {
        return Err("daftar kolase kosong".to_string());
    }
    if paths.len() > 500 {
        return Err("kolase dibatasi 500 gambar".to_string());
    }
    if gap > 10_000 {
        return Err("jarak kolase dibatasi 10000 piksel".to_string());
    }
    let n = paths.len() as u32;
    let cols = if cols == 0 {
        (n as f64).sqrt().ceil() as u32
    } else {
        cols
    }
    .clamp(1, n);
    let rows = n.div_ceil(cols);
    let mut widths = Vec::with_capacity(paths.len());
    let mut heights = Vec::with_capacity(paths.len());
    for path in paths {
        let (w, h, _) = dimensions_path(path)?;
        widths.push(w);
        heights.push(h);
    }
    let cell_w = median(&mut widths);
    let cell_h = median(&mut heights);
    let total_w = cols as u64 * cell_w as u64 + (cols as u64 - 1) * gap as u64;
    let total_h = rows as u64 * cell_h as u64 + (rows as u64 - 1) * gap as u64;
    let warning = combine_warning(total_w, total_h);
    if max_side.is_none() {
        if total_w > u32::MAX as u64 || total_h > u32::MAX as u64 {
            return Err("hasil kolase terlalu besar".to_string());
        }
        check_limits(total_w as u32, total_h as u32)?;
    }
    let scale = match max_side {
        Some(limit) => {
            let long = total_w.max(total_h) as f64;
            if long > limit as f64 {
                limit as f64 / long
            } else {
                1.0
            }
        }
        None => 1.0,
    };
    let render_cell_w = ((cell_w as f64 * scale).round() as u32).max(1);
    let render_cell_h = ((cell_h as f64 * scale).round() as u32).max(1);
    let render_gap = (gap as f64 * scale).round() as u32;
    let canvas_w = cols * render_cell_w + (cols - 1) * render_gap;
    let canvas_h = rows * render_cell_h + (rows - 1) * render_gap;
    check_limits(canvas_w, canvas_h)?;
    let mut canvas = ImageBuffer::from_pixel(canvas_w, canvas_h, Rgba(bg));
    for (i, path) in paths.iter().enumerate() {
        let decoded = decode_path(path)?;
        let cell = crop_center_to_cell(&decoded.image, render_cell_w, render_cell_h);
        let col = i as u32 % cols;
        let row = i as u32 / cols;
        let ox = col * (render_cell_w + render_gap);
        let oy = row * (render_cell_h + render_gap);
        let rgba = cell.to_rgba8();
        for (px, py, p) in rgba.enumerate_pixels() {
            crate::draw::blend_pixel(
                &mut canvas,
                (ox + px) as i32,
                (oy + py) as i32,
                p.0,
                1.0,
            );
        }
    }
    Ok((
        DynamicImage::ImageRgba8(canvas),
        total_w.min(u32::MAX as u64) as u32,
        total_h.min(u32::MAX as u64) as u32,
        warning,
    ))
}

pub fn collage_preview(
    paths: &[PathBuf],
    cols: u32,
    gap: u32,
    bg: [u8; 4],
) -> Result<LayoutPreview, String> {
    let (img, width, height, warning) =
        collage_render(paths, cols, gap, bg, Some(PROXY_LONG_SIDE))?;
    let (data_url, _, _) = scaled_data_url(&img, PROXY_LONG_SIDE)?;
    Ok(LayoutPreview {
        proxy: data_url.clone(),
        data_url,
        width,
        height,
        warning,
    })
}

/// Ekspor kolase ke folder tujuan sebagai kolase.<ext>; tabrakan
/// nama diberi nomor, berkas lama tidak ditimpa.
#[allow(clippy::too_many_arguments)]
pub fn collage_export(
    paths: &[PathBuf],
    cols: u32,
    gap: u32,
    bg: [u8; 4],
    out_dir: &Path,
    format_name: &str,
    quality: u8,
) -> Result<LayoutReport, String> {
    let format = parse_format(format_name)?;
    let (img, width, height, _warning) = collage_render(paths, cols, gap, bg, None)?;
    let bytes = if format == image::ImageFormat::Jpeg {
        encode_image(&flatten_to_color(&img, bg), format_name, quality)?
    } else {
        encode_image(&img, format_name, quality)?
    };
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("folder tujuan tidak bisa dibuat: {e}"))?;
    let file_name = format!("kolase.{}", extension_for(format));
    validate_file_name(&file_name)?;
    let target = unique_path(&safe_join(out_dir, &file_name)?);
    write_atomic(&target, &bytes)?;
    let mut note = String::new();
    if let Some(webp_note) = format_note(format_name) {
        note.push_str(webp_note);
    }
    let path_text = target.to_string_lossy().to_string();
    Ok(LayoutReport {
        report: format!(
            "Kolase {} gambar menjadi {width}x{height} piksel: {path_text}",
            paths.len()
        ),
        path: Some(path_text.clone()),
        files: vec![path_text],
        count: 1,
        width,
        height,
        bytes: bytes.len() as u64,
        note,
    })
}

/// Buat GIF animasi dari beberapa gambar. Frame ter-orientasi,
/// ukuran seragam (potong tengah ke rasio frame pertama), lebar
/// dibatasi max_width (0 berarti maks 1920), delay dijepit
/// 20..10000 ms dan dibulatkan ke kelipatan 10 ms (satuan GIF),
/// berulang tanpa henti. Tulis atomik; tujuan yang sudah ada
/// diberi nomor, tidak ditimpa.
pub fn gif_create(
    paths: &[PathBuf],
    out_path: &Path,
    delay_ms: u32,
    max_width: u32,
) -> Result<LayoutReport, String> {
    if paths.is_empty() {
        return Err("daftar GIF kosong".to_string());
    }
    if paths.len() > 500 {
        return Err("GIF dibatasi 500 frame".to_string());
    }
    let delay_ms = ((delay_ms.clamp(20, 10_000) + 5) / 10 * 10).max(20);
    let mut dims = Vec::with_capacity(paths.len());
    for path in paths {
        let (w, h, _) = dimensions_path(path)?;
        dims.push((w, h));
    }
    let widest = dims.iter().map(|d| d.0).max().unwrap_or(1);
    let frame_w = if max_width > 0 {
        max_width.min(widest)
    } else {
        widest.min(1920)
    }
    .clamp(1, 4096);
    let (first_w, first_h) = dims[0];
    let frame_h = ((frame_w as f64 * first_h as f64 / first_w as f64).round() as u32)
        .clamp(1, 4096);
    check_limits(frame_w, frame_h)?;

    let mut buf: Vec<u8> = Vec::new();
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(&mut buf);
        encoder
            .set_repeat(image::codecs::gif::Repeat::Infinite)
            .map_err(|e| format!("gagal menyiapkan encoder GIF: {e}"))?;
        for path in paths {
            let decoded = decode_path(path)?;
            let frame = crop_center_to_cell(&decoded.image, frame_w, frame_h).to_rgba8();
            encoder
                .encode_frame(image::Frame::from_parts(
                    frame,
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(delay_ms, 1),
                ))
                .map_err(|e| format!("gagal encode frame GIF: {e}"))?;
        }
    }
    let file_name = out_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .ok_or_else(|| "path tujuan GIF tanpa nama berkas".to_string())?;
    validate_file_name(&file_name)?;
    if !file_name.to_ascii_lowercase().ends_with(".gif") {
        return Err("berkas tujuan GIF harus berekstensi .gif".to_string());
    }
    let parent = out_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&parent)
        .map_err(|e| format!("folder tujuan tidak bisa dibuat: {e}"))?;
    let target = unique_path(&safe_join(&parent, &file_name)?);
    let renamed = target != out_path;
    write_atomic(&target, &buf)?;
    let path_text = target.to_string_lossy().to_string();
    let mut note = format!(
        "GIF {} frame, delay {delay_ms} ms per frame, berulang tanpa henti.",
        paths.len()
    );
    if renamed {
        note.push_str(" Nama tujuan sudah ada, hasil diberi nomor.");
    }
    Ok(LayoutReport {
        report: format!(
            "GIF animasi {} frame {frame_w}x{frame_h} piksel: {path_text}",
            paths.len()
        ),
        path: Some(path_text.clone()),
        files: vec![path_text],
        count: paths.len(),
        width: frame_w,
        height: frame_h,
        bytes: buf.len() as u64,
        note,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_png(dir: &Path, name: &str, w: u32, h: u32, color: [u8; 4]) -> PathBuf {
        let path = dir.join(name);
        let img = ImageBuffer::from_pixel(w, h, Rgba(color));
        DynamicImage::ImageRgba8(img).save(&path).unwrap();
        path
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rovira-layout-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn gabung_vertikal_dan_grid_dimensi() {
        let dir = temp_dir("gabung");
        let a = write_png(&dir, "a.png", 40, 30, [255, 0, 0, 255]);
        let b = write_png(&dir, "b.png", 20, 10, [0, 255, 0, 255]);
        let c = write_png(&dir, "c.png", 40, 30, [0, 0, 255, 255]);
        let paths = vec![a.clone(), b.clone()];

        // Vertikal tanpa label: lebar maks 40, tinggi 30+5+10.
        let (img, w, h, warning) =
            combine_render(&paths, "vertical", 0, 5, [255, 255, 255, 255], false, None).unwrap();
        assert_eq!((w, h), (40, 45));
        assert_eq!(img.dimensions(), (40, 45));
        assert!(warning.is_none());

        // Horizontal: lebar 40+5+20, tinggi maks 30.
        let (_, w, h, _) = combine_render(
            &paths,
            "horizontal",
            0,
            5,
            [255, 255, 255, 255],
            false,
            None,
        )
        .unwrap();
        assert_eq!((w, h), (65, 30));

        // Grid 2 kolom 3 gambar: sel 40x30, 2 baris.
        let (_, w, h, _) =
            combine_render(&[a, b, c], "grid", 2, 5, [255, 255, 255, 255], false, None).unwrap();
        assert_eq!((w, h), (85, 65));

        // Label menambah tinggi tiap baris vertikal.
        let (_, _, h_label, _) =
            combine_render(&paths, "vertical", 0, 5, [255, 255, 255, 255], true, None).unwrap();
        assert!(h_label > 45);

        // Mode tidak dikenal gagal.
        assert!(combine_render(&paths, "miring", 0, 0, [0, 0, 0, 255], false, None).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn belah_potongan_overlap_dan_ekspor() {
        // 101x50, 2 baris 3 kolom, jarak 2, overlap 3.
        let pieces = split_pieces(101, 50, 2, 3, 2, 3, "foto").unwrap();
        assert_eq!(pieces.len(), 6);
        assert_eq!(pieces[0].name, "foto_001");
        assert_eq!(pieces[5].name, "foto_006");
        // Sumbu x: tersedia 97, segmen 33,32,32 mulai 0,35,69.
        // Potongan pertama dijepit kiri, lebar 33+3.
        assert_eq!((pieces[0].x, pieces[0].w), (0, 36));
        // Potongan tengah meluas dua sisi: x 32, lebar 32+6.
        assert_eq!((pieces[1].x, pieces[1].w), (32, 38));
        // Potongan terakhir dijepit kanan 101.
        assert_eq!(pieces[2].x + pieces[2].w, 101);
        // Tanpa overlap dan jarak, potongan menutup gambar pas.
        let plain = split_pieces(100, 40, 2, 4, 0, 0, "x").unwrap();
        assert_eq!(plain.iter().map(|p| p.w).max(), Some(25));
        assert_eq!(plain[7].x + plain[7].w, 100);
        assert_eq!(plain[7].y + plain[7].h, 40);

        let dir = temp_dir("belah");
        let src = write_png(&dir, "sumber.png", 60, 40, [10, 20, 30, 255]);
        let out = dir.join("keluar");
        let result = split_export(&src, 2, 3, 0, 2, &out, "potong", "png", 90).unwrap();
        assert_eq!(result.count, 6);
        assert!(out.join("potong_001.png").exists());
        assert!(out.join("potong_006.png").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn kolase_grid_sel_seragam_dan_ekspor() {
        let dir = temp_dir("kolase");
        // Ukuran campur: median lebar 40, median tinggi 30.
        let a = write_png(&dir, "a.png", 40, 30, [255, 0, 0, 255]);
        let b = write_png(&dir, "b.png", 80, 20, [0, 255, 0, 255]);
        let c = write_png(&dir, "c.png", 20, 60, [0, 0, 255, 255]);
        let d = write_png(&dir, "d.png", 40, 30, [255, 255, 0, 255]);
        let paths = vec![a, b, c, d];
        // 2 kolom, jarak 4: lebar 2*40+4, tinggi 2*30+4.
        let (img, w, h, _) =
            collage_render(&paths, 2, 4, [255, 255, 255, 255], None).unwrap();
        assert_eq!((w, h), (84, 64));
        assert_eq!(img.dimensions(), (84, 64));
        let rgba = img.to_rgba8();
        // Sel kiri atas merah, celah jarak putih, sel kanan hijau.
        assert_eq!(rgba.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(rgba.get_pixel(41, 0).0, [255, 255, 255, 255]);
        assert_eq!(rgba.get_pixel(83, 0).0, [0, 255, 0, 255]);
        assert_eq!(rgba.get_pixel(83, 63).0, [255, 255, 0, 255]);

        let preview = collage_preview(&paths, 2, 4, [0, 0, 0, 255]).unwrap();
        assert_eq!((preview.width, preview.height), (84, 64));
        assert!(preview.data_url.starts_with("data:image/"));
        assert_eq!(preview.proxy, preview.data_url);

        let out = dir.join("keluar");
        let report = collage_export(&paths, 2, 4, [255, 255, 255, 255], &out, "png", 90).unwrap();
        assert_eq!(report.count, 1);
        assert!(out.join("kolase.png").exists());
        // Ekspor kedua tidak menimpa, diberi nomor.
        let report2 =
            collage_export(&paths, 2, 4, [255, 255, 255, 255], &out, "webp", 90).unwrap();
        assert!(out.join("kolase.webp").exists());
        assert!(report2.note.contains("lossless"));
        assert!(collage_render(&[], 2, 0, [0, 0, 0, 255], None).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gif_animasi_frame_delay_dan_atomik() {
        let dir = temp_dir("gif");
        let a = write_png(&dir, "a.png", 60, 40, [255, 0, 0, 255]);
        let b = write_png(&dir, "b.png", 30, 30, [0, 255, 0, 255]);
        let c = write_png(&dir, "c.png", 90, 30, [0, 0, 255, 255]);
        let out = dir.join("animasi.gif");
        // Lebar maks 30, rasio frame pertama 60x40 -> 30x20.
        let report = gif_create(&[a.clone(), b, c], &out, 120, 30).unwrap();
        assert_eq!(report.count, 3);
        assert_eq!((report.width, report.height), (30, 20));
        assert!(report.note.contains("delay 120 ms"));
        let bytes = std::fs::read(&out).unwrap();
        assert_eq!(&bytes[0..6], b"GIF89a");
        assert_eq!(crate::pipeline::gif_frame_count(&bytes), Some(3));
        let decoded = decode_path(&out).unwrap();
        assert_eq!(decoded.frame_count, Some(3));
        assert_eq!(decoded.image.dimensions(), (30, 20));
        // Tujuan sama lagi: diberi nomor, berkas lama utuh.
        let report2 = gif_create(&[a], &out, 50, 0).unwrap();
        assert!(report2.path.unwrap().contains("animasi (1).gif"));
        assert_eq!(std::fs::read(&out).unwrap(), bytes);
        // Ekstensi salah ditolak.
        assert!(gif_create(&[dir.join("a.png")], &dir.join("x.png"), 100, 0).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
