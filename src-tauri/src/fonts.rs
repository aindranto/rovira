//! Font sistem 0.6: enumerasi folder font Windows/Linux/macOS dan
//! render teks TrueType/OpenType lewat ab_glyph (dipin di Cargo.toml).
//! Bila tidak ada font yang terbaca, pemanggil jatuh ke huruf bitmap
//! orisinal dan UI menampilkan catatan jujur. Font tidak pernah
//! diunduh dan tidak dibundel; yang dipakai font milik sistem.

use crate::draw::{blend_pixel, Rgba8};
use ab_glyph::{point, Font, FontArc, PxScale, ScaleFont};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug, Serialize)]
pub struct FontInfo {
    pub family: String,
    pub path: String,
    pub bold: bool,
    pub italic: bool,
}

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(windir) = std::env::var("WINDIR") {
        dirs.push(Path::new(&windir).join("Fonts"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(
            Path::new(&local)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }
    // Cadangan Windows bila variabel lingkungan tidak ada.
    dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(Path::new(&home).join(".fonts"));
        dirs.push(Path::new(&home).join(".local/share/fonts"));
        dirs.push(Path::new(&home).join("Library/Fonts"));
    }
    dirs.push(PathBuf::from("/usr/share/fonts"));
    dirs.push(PathBuf::from("/usr/local/share/fonts"));
    dirs.push(PathBuf::from("/Library/Fonts"));
    dirs.push(PathBuf::from("/System/Library/Fonts"));
    dirs
}

fn collect_font_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 3 || out.len() >= 3000 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_font_files(&path, depth + 1, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc") {
                out.push(path);
            }
        }
        if out.len() >= 3000 {
            return;
        }
    }
}

fn be_u16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]))
}
fn be_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes([
        *bytes.get(at)?,
        *bytes.get(at + 1)?,
        *bytes.get(at + 2)?,
        *bytes.get(at + 3)?,
    ]))
}

/// Nama keluarga dari tabel `name` sfnt (nameID 16 lalu 1).
/// Parser kecil hanya-baca; berkas aneh menghasilkan None.
fn family_from_name_table(bytes: &[u8]) -> Option<String> {
    let mut base = 0usize;
    if bytes.get(0..4) == Some(b"ttcf") {
        base = be_u32(bytes, 12)? as usize;
    }
    let num_tables = be_u16(bytes, base + 4)? as usize;
    let mut name_off = None;
    for i in 0..num_tables.min(64) {
        let rec = base + 12 + i * 16;
        if bytes.get(rec..rec + 4) == Some(b"name") {
            name_off = Some(be_u32(bytes, rec + 8)? as usize);
            break;
        }
    }
    let name_off = name_off?;
    let count = be_u16(bytes, name_off + 2)? as usize;
    let storage = name_off + be_u16(bytes, name_off + 4)? as usize;
    let mut best: Option<(u8, String)> = None;
    for i in 0..count.min(256) {
        let rec = name_off + 6 + i * 12;
        let platform = be_u16(bytes, rec)?;
        let encoding = be_u16(bytes, rec + 2)?;
        let name_id = be_u16(bytes, rec + 6)?;
        let len = be_u16(bytes, rec + 8)? as usize;
        let off = be_u16(bytes, rec + 10)? as usize;
        if name_id != 1 && name_id != 16 {
            continue;
        }
        let raw = bytes.get(storage + off..storage + off + len)?;
        let text = if platform == 3 || platform == 0 {
            // UTF-16BE (Windows/Unicode).
            let units: Vec<u16> = raw
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16(&units).ok()?
        } else if platform == 1 && encoding == 0 {
            raw.iter().map(|b| *b as char).collect::<String>()
        } else {
            continue;
        };
        let text = text.trim().trim_matches('\0').trim().to_string();
        if text.is_empty() || text.len() > 120 {
            continue;
        }
        // Prioritas: nameID 16 (typographic family) di atas 1.
        let score = if name_id == 16 { 2 } else { 1 };
        if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best = Some((score, text));
        }
    }
    best.map(|(_, t)| t)
}

fn style_from_name(text: &str) -> (bool, bool) {
    let lower = text.to_ascii_lowercase();
    let bold = lower.contains("bold")
        || lower.contains("black")
        || lower.contains("heavy")
        || lower.ends_with("bd")
        || lower.contains("-bd")
        || lower.contains("semibold")
        || lower.contains("demibold");
    let italic = lower.contains("italic")
        || lower.contains("oblique")
        || lower.ends_with("it")
        || lower.contains("-it");
    (bold, italic)
}

fn scan_fonts() -> Vec<FontInfo> {
    let mut files = Vec::new();
    for dir in font_dirs() {
        collect_font_files(&dir, 0, &mut files);
    }
    files.sort();
    files.dedup();
    let mut fonts = Vec::new();
    for path in files {
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        // Baca awalan berkas saja untuk tabel name (font bisa besar).
        let family = std::fs::File::open(&path)
            .and_then(|mut f| {
                use std::io::Read;
                let mut buf = vec![0u8; 512 * 1024];
                let n = f.read(&mut buf)?;
                buf.truncate(n);
                Ok(buf)
            })
            .ok()
            .and_then(|bytes| family_from_name_table(&bytes))
            .unwrap_or_else(|| stem.clone());
        let (bold, italic) = style_from_name(&stem);
        fonts.push(FontInfo {
            family,
            path: path.to_string_lossy().to_string(),
            bold,
            italic,
        });
    }
    fonts.sort_by(|a, b| {
        a.family
            .to_ascii_lowercase()
            .cmp(&b.family.to_ascii_lowercase())
            .then(a.bold.cmp(&b.bold))
            .then(a.italic.cmp(&b.italic))
            .then(a.path.cmp(&b.path))
    });
    fonts
}

/// Daftar font sistem (cache seumur proses). Kosong berarti tidak
/// ada font terbaca; UI wajib menampilkan fallback bitmap jujur.
pub fn list_system_fonts() -> Vec<FontInfo> {
    static FONTS: OnceLock<Vec<FontInfo>> = OnceLock::new();
    FONTS.get_or_init(scan_fonts).clone()
}

const PREFERRED: &[&str] = &[
    "Segoe UI",
    "Arial",
    "Helvetica Neue",
    "DejaVu Sans",
    "Noto Sans",
    "Liberation Sans",
    "Verdana",
    "Tahoma",
];

/// Pilih berkas font untuk keluarga + gaya. Keluarga kosong berarti
/// font bawaan sistem yang dikenal; tidak ketemu berarti None.
pub fn resolve_font(family: Option<&str>, bold: bool, italic: bool) -> Option<PathBuf> {
    let fonts = list_system_fonts();
    if fonts.is_empty() {
        return None;
    }
    let wanted: Vec<String> = match family.map(str::trim).filter(|s| !s.is_empty()) {
        Some(name) => vec![name.to_ascii_lowercase()],
        None => PREFERRED.iter().map(|s| s.to_ascii_lowercase()).collect(),
    };
    for want in &wanted {
        let mut best: Option<(i32, &FontInfo)> = None;
        for font in &fonts {
            if font.family.to_ascii_lowercase() != *want {
                continue;
            }
            let mut score = 0;
            if font.bold == bold {
                score += 2;
            }
            if font.italic == italic {
                score += 2;
            }
            if best.map(|(s, _)| score > s).unwrap_or(true) {
                best = Some((score, font));
            }
        }
        if let Some((_, font)) = best {
            return Some(PathBuf::from(&font.path));
        }
    }
    // Keluarga diminta tetapi tidak ada: jangan diam-diam mengganti
    // ke font lain yang jauh; pemanggil memakai fallback bitmap.
    // Tanpa permintaan keluarga: font pertama yang ada.
    if family.map(str::trim).filter(|s| !s.is_empty()).is_some() {
        None
    } else {
        fonts.first().map(|f| PathBuf::from(&f.path))
    }
}

fn load_font(path: &Path) -> Option<FontArc> {
    static CACHE: OnceLock<Mutex<HashMap<String, FontArc>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = path.to_string_lossy().to_string();
    if let Ok(guard) = cache.lock() {
        if let Some(font) = guard.get(&key) {
            return Some(font.clone());
        }
    }
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() > 64 * 1024 * 1024 {
        return None;
    }
    let font = FontArc::try_from_vec(bytes).ok()?;
    if let Ok(mut guard) = cache.lock() {
        if guard.len() >= 8 {
            guard.clear();
        }
        guard.insert(key, font.clone());
    }
    Some(font)
}

#[derive(Clone, Copy, Default)]
pub struct TextStyle {
    pub bold: bool,
    pub italic: bool,
    pub outline_color: Option<[u8; 4]>,
    pub outline_width: u32,
    pub shadow_color: Option<[u8; 4]>,
    pub shadow_dx: i32,
    pub shadow_dy: i32,
}

/// Ukuran teks font sistem (lebar, tinggi) piksel. None bila font
/// tidak tersedia.
pub fn system_text_size(text: &str, size: u32, family: Option<&str>, bold: bool, italic: bool) -> Option<(u32, u32)> {
    let path = resolve_font(family, bold, italic)?;
    let font = load_font(&path)?;
    let scale = PxScale::from(size.clamp(6, 2000) as f32);
    let scaled = font.as_scaled(scale);
    let mut max_w = 0f32;
    let mut lines = 0u32;
    for line in text.split('\n') {
        lines += 1;
        let mut w = 0f32;
        let mut prev = None;
        for c in line.chars() {
            let id = font.glyph_id(c);
            if let Some(p) = prev {
                w += scaled.kern(p, id);
            }
            w += scaled.h_advance(id);
            prev = Some(id);
        }
        max_w = max_w.max(w);
    }
    let line_h = scaled.height() + scaled.line_gap();
    Some((
        max_w.ceil().max(0.0) as u32,
        (line_h * lines.max(1) as f32).ceil().max(0.0) as u32,
    ))
}

/// Gambar teks font sistem. x,y pojok kiri atas kotak teks.
/// Mengembalikan false bila font tidak tersedia/gagal, supaya
/// pemanggil memakai huruf bitmap orisinal (fallback jujur).
#[allow(clippy::too_many_arguments)]
pub fn draw_system_text(
    img: &mut Rgba8,
    x: i32,
    y: i32,
    size: u32,
    color: [u8; 4],
    opacity: f32,
    text: &str,
    family: Option<&str>,
    style: TextStyle,
) -> bool {
    let Some(path) = resolve_font(family, style.bold, style.italic) else {
        return false;
    };
    let Some(font) = load_font(&path) else {
        return false;
    };
    // Varian tebal/miring asli lebih baik; sintetis hanya bila
    // berkas terpilih tidak membawa gaya itu.
    let chosen = list_system_fonts()
        .into_iter()
        .find(|f| Path::new(&f.path) == path);
    let synth_bold = style.bold && !chosen.as_ref().map(|f| f.bold).unwrap_or(false);
    let synth_italic = style.italic && !chosen.as_ref().map(|f| f.italic).unwrap_or(false);

    let size = size.clamp(6, 2000);
    let scale = PxScale::from(size as f32);
    let scaled = font.as_scaled(scale);
    let ascent = scaled.ascent();
    let line_h = scaled.height() + scaled.line_gap();

    // Kumpulkan glyph sekali, gambar berlapis: bayangan, garis
    // tepi, lalu isi. Urutan ini membuat outline tidak menelan isi.
    struct Placed {
        glyph: ab_glyph::Glyph,
    }
    let mut placed: Vec<Placed> = Vec::new();
    for (line_idx, line) in text.split('\n').enumerate() {
        let baseline = y as f32 + ascent + line_idx as f32 * line_h;
        let mut cursor = x as f32;
        let mut prev = None;
        for c in line.chars() {
            let id = font.glyph_id(c);
            if let Some(p) = prev {
                cursor += scaled.kern(p, id);
            }
            placed.push(Placed {
                glyph: id.with_scale_and_position(scale, point(cursor, baseline)),
            });
            cursor += scaled.h_advance(id);
            prev = Some(id);
        }
    }
    if placed.is_empty() {
        return true;
    }

    let draw_layer = |img: &mut Rgba8, dx: i32, dy: i32, layer_color: [u8; 4], layer_opacity: f32| {
        for item in &placed {
            let Some(outlined) = font.outline_glyph(item.glyph.clone()) else {
                continue;
            };
            let bounds = outlined.px_bounds();
            let bold_passes: &[i32] = if synth_bold {
                &[0, 1]
            } else {
                &[0]
            };
            for &bx in bold_passes {
                outlined.draw(|gx, gy, coverage| {
                    if coverage <= 0.0 {
                        return;
                    }
                    let shear = if synth_italic {
                        ((bounds.max.y - (bounds.min.y + gy as f32)) * 0.22).round() as i32
                    } else {
                        0
                    };
                    let px = bounds.min.x as i32 + gx as i32 + dx + bx + shear;
                    let py = bounds.min.y as i32 + gy as i32 + dy;
                    blend_pixel(img, px, py, layer_color, layer_opacity * coverage);
                });
            }
        }
    };

    if let Some(shadow) = style.shadow_color {
        if style.shadow_dx != 0 || style.shadow_dy != 0 {
            draw_layer(img, style.shadow_dx, style.shadow_dy, shadow, opacity);
        }
    }
    if let Some(outline) = style.outline_color {
        let w = style.outline_width.clamp(1, 24) as i32;
        for dy in -w..=w {
            for dx in -w..=w {
                if dx == 0 && dy == 0 {
                    continue;
                }
                if dx * dx + dy * dy > w * w + w {
                    continue;
                }
                draw_layer(img, dx, dy, outline, opacity);
            }
        }
    }
    draw_layer(img, 0, 0, color, opacity);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    #[test]
    fn enumerasi_font_tidak_panic_dan_terurut() {
        let fonts = list_system_fonts();
        // Di mesin uji bisa kosong; yang diuji kontraknya.
        for pair in fonts.windows(2) {
            assert!(
                pair[0].family.to_ascii_lowercase() <= pair[1].family.to_ascii_lowercase()
            );
        }
        for font in &fonts {
            assert!(!font.family.is_empty());
            assert!(Path::new(&font.path).exists());
        }
    }

    #[test]
    fn keluarga_tidak_ada_jatuh_ke_fallback() {
        assert!(resolve_font(Some("Keluarga Font Pasti Tidak Ada 12345"), false, false).is_none());
        let mut img = ImageBuffer::from_pixel(200, 60, Rgba([0, 0, 0, 255]));
        let drawn = draw_system_text(
            &mut img,
            4,
            4,
            32,
            [255, 255, 255, 255],
            1.0,
            "Halo",
            Some("Keluarga Font Pasti Tidak Ada 12345"),
            TextStyle::default(),
        );
        assert!(!drawn, "font tidak ada harus false supaya bitmap dipakai");
        assert!(img.pixels().all(|p| p[0] == 0));
    }

    #[test]
    fn teks_font_sistem_mengubah_piksel_bila_ada() {
        let fonts = list_system_fonts();
        if fonts.is_empty() {
            return; // mesin tanpa font: fallback sudah diuji di atas
        }
        let mut img = ImageBuffer::from_pixel(320, 90, Rgba([0, 0, 0, 255]));
        let drawn = draw_system_text(
            &mut img,
            6,
            6,
            44,
            [255, 255, 255, 255],
            1.0,
            "Rovira 123",
            None,
            TextStyle {
                bold: true,
                italic: true,
                outline_color: Some([255, 0, 0, 255]),
                outline_width: 2,
                shadow_color: Some([0, 0, 255, 255]),
                shadow_dx: 3,
                shadow_dy: 3,
            },
        );
        assert!(drawn);
        assert!(img.pixels().filter(|p| p[0] > 120).count() > 80);
        let (w, h) = system_text_size("Rovira 123", 44, None, true, false).unwrap();
        assert!(w > 80 && h >= 30, "ukuran teks {w}x{h}");
    }
}
