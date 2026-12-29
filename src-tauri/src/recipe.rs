//! Resep edit berversi. Render final selalu dihitung ulang dari
//! sumber asli dan resep yang sama, jadi ekspor deterministik.
//! Undo/redo menyimpan salinan resep, bukan bitmap penuh.
//!
//! Tiap operasi punya field `enabled` dengan default true, jadi
//! resep lama tanpa field itu tetap terbaca dan UI dapat mematikan
//! operasi tanpa menghapusnya dari daftar.

use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};
use serde::{Deserialize, Serialize};

pub const RECIPE_VERSION: u32 = 1;

fn default_true() -> bool {
    true
}

/// Bawaan slider efek UI (0-100). 70 terasa jelas untuk semua
/// efek tanpa langsung maksimum; blur 70 = radius 18 dari 25.
fn default_amount() -> f32 {
    70.0
}

fn default_text_size() -> u32 {
    24
}

fn default_thickness() -> u32 {
    3
}

fn default_block() -> u32 {
    12
}

/// Warna operasi: hex "#rrggbb" dari UI baru, atau array RGB/RGBA.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColorSpec {
    Hex(String),
    Rgba([u8; 4]),
    Rgb([u8; 3]),
}

impl Default for ColorSpec {
    fn default() -> Self {
        ColorSpec::Hex("#000000".to_string())
    }
}

impl ColorSpec {
    pub fn to_rgba(&self) -> Result<[u8; 4], String> {
        match self {
            ColorSpec::Hex(text) => crate::pipeline::parse_hex_color(text),
            ColorSpec::Rgba(c) => Ok(*c),
            ColorSpec::Rgb(c) => Ok([c[0], c[1], c[2], 255]),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recipe {
    pub version: u32,
    pub ops: Vec<Op>,
}

impl Default for Recipe {
    fn default() -> Self {
        Recipe {
            version: RECIPE_VERSION,
            ops: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Op {
    Rotate {
        deg: i32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Flip {
        /// true: cermin kiri-kanan. false: cermin atas-bawah.
        horizontal: bool,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Crop {
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Resize {
        w: u32,
        h: u32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Border {
        /// Lebar bingkai piksel. Kanvas membesar 2*size.
        size: u32,
        #[serde(default)]
        color: ColorSpec,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Color {
        #[serde(default)]
        exposure: f32,
        #[serde(default)]
        brightness: f32,
        #[serde(default)]
        contrast: f32,
        #[serde(default)]
        saturation: f32,
        /// -100..100. Positif lebih hangat, negatif lebih dingin.
        #[serde(default)]
        temperature: f32,
        /// -100..100. Positif ke magenta, negatif ke hijau.
        #[serde(default)]
        tint: f32,
        /// Geser hue dalam derajat, -180..180.
        #[serde(default)]
        hue: f32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Effect {
        /// grayscale | sepia | negative | sharpen | blur | vignette
        kind: String,
        /// Kekuatan slider 0..100 untuk SEMUA efek, monoton:
        /// 0 tanpa efek, 100 maksimum. Di luar rentang dijepit.
        /// Hilang berarti 70 (bawaan slider UI).
        #[serde(default = "default_amount")]
        amount: f32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Text {
        text: String,
        x: i32,
        y: i32,
        /// Tinggi huruf target piksel. Skala bitmap = size/7.
        #[serde(default = "default_text_size")]
        size: u32,
        #[serde(default)]
        color: ColorSpec,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Shape {
        /// rect | ellipse | line
        kind: String,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        #[serde(default)]
        color: ColorSpec,
        #[serde(default = "default_true")]
        filled: bool,
        #[serde(default = "default_thickness")]
        thickness: u32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Mosaic {
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        #[serde(default = "default_block")]
        block: u32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    Brush {
        /// Titik dalam koordinat gambar pada tahap resep ini.
        points: Vec<[f32; 2]>,
        radius: f32,
        color: [u8; 3],
        opacity: f32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    /// Luruskan: putar sudut kecil -15..15 derajat, kanvas tetap,
    /// sudut kosong dipotong tengah (bukan diperbesar).
    Straighten {
        angle: f32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    /// Perbaiki otomatis: rentang kontras persentil + saturasi ringan.
    AutoEnhance {
        #[serde(default = "default_amount")]
        amount: f32,
        #[serde(default = "default_true")]
        enabled: bool,
    },
    /// Cut Out manual: poligon titik gambar; di luar poligon jadi
    /// transparan. Bukan AI, tepi mengikuti titik pengguna.
    CutOut {
        points: Vec<[f32; 2]>,
        #[serde(default = "default_true")]
        enabled: bool,
    },
}

impl Op {
    pub fn enabled(&self) -> bool {
        match self {
            Op::Rotate { enabled, .. }
            | Op::Flip { enabled, .. }
            | Op::Crop { enabled, .. }
            | Op::Resize { enabled, .. }
            | Op::Border { enabled, .. }
            | Op::Color { enabled, .. }
            | Op::Effect { enabled, .. }
            | Op::Text { enabled, .. }
            | Op::Shape { enabled, .. }
            | Op::Mosaic { enabled, .. }
            | Op::Brush { enabled, .. }
            | Op::Straighten { enabled, .. }
            | Op::AutoEnhance { enabled, .. }
            | Op::CutOut { enabled, .. } => *enabled,
        }
    }
}

pub fn apply_recipe(source: &DynamicImage, recipe: &Recipe) -> Result<DynamicImage, String> {
    if recipe.version != RECIPE_VERSION {
        return Err(format!("versi resep {} tidak dikenal", recipe.version));
    }
    let mut img = source.clone();
    for op in &recipe.ops {
        if !op.enabled() {
            continue;
        }
        img = apply_op(img, op)?;
    }
    Ok(img)
}

fn apply_op(img: DynamicImage, op: &Op) -> Result<DynamicImage, String> {
    match op {
        Op::Rotate { deg, .. } => {
            let d = ((deg % 360) + 360) % 360;
            Ok(match d {
                0 => img,
                90 => img.rotate90(),
                180 => img.rotate180(),
                270 => img.rotate270(),
                _ => return Err("rotate hanya kelipatan 90 derajat".to_string()),
            })
        }
        Op::Flip { horizontal, .. } => Ok(if *horizontal {
            img.fliph()
        } else {
            img.flipv()
        }),
        Op::Crop { x, y, w, h, .. } => {
            let (iw, ih) = img.dimensions();
            if *w == 0 || *h == 0 || *x >= iw || *y >= ih {
                return Err("area crop di luar gambar".to_string());
            }
            let cw = (*w).min(iw - *x);
            let ch = (*h).min(ih - *y);
            Ok(img.crop_imm(*x, *y, cw, ch))
        }
        Op::Resize { w, h, .. } => {
            if *w == 0 || *h == 0 {
                return Err("ukuran resize nol".to_string());
            }
            crate::pipeline::check_limits(*w, *h)?;
            Ok(img.resize_exact(*w, *h, image::imageops::FilterType::Triangle))
        }
        Op::Border { size, color, .. } => apply_border(img, *size, color.to_rgba()?),
        Op::Color {
            exposure,
            brightness,
            contrast,
            saturation,
            temperature,
            tint,
            hue,
            ..
        } => Ok(apply_color(
            img,
            *exposure,
            *brightness,
            *contrast,
            *saturation,
            *temperature,
            *tint,
            *hue,
        )),
        Op::Effect { kind, amount, .. } => apply_effect(img, kind, *amount),
        Op::Text {
            text,
            x,
            y,
            size,
            color,
            ..
        } => {
            let mut rgba = img.to_rgba8();
            let scale = ((*size as f32 / 7.0).round() as u32).clamp(1, 128);
            crate::draw::draw_text(&mut rgba, *x, *y, scale, color.to_rgba()?, 1.0, text);
            Ok(DynamicImage::ImageRgba8(rgba))
        }
        Op::Shape {
            kind,
            x,
            y,
            w,
            h,
            color,
            filled,
            thickness,
            ..
        } => apply_shape(
            img,
            kind,
            *x,
            *y,
            *w,
            *h,
            color.to_rgba()?,
            *filled,
            *thickness,
        ),
        Op::Mosaic {
            x, y, w, h, block, ..
        } => Ok(apply_mosaic(img, *x, *y, *w, *h, *block)),
        Op::Brush {
            points,
            radius,
            color,
            opacity,
            ..
        } => Ok(apply_brush(img, points, *radius, *color, *opacity)),
        Op::Straighten { angle, .. } => Ok(apply_straighten(img, *angle)),
        Op::AutoEnhance { amount, .. } => Ok(apply_auto_enhance(img, *amount)),
        Op::CutOut { points, .. } => apply_cutout(img, points),
    }
}

fn clamp255(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn apply_border(img: DynamicImage, size: u32, color: [u8; 4]) -> Result<DynamicImage, String> {
    if size == 0 {
        return Ok(img);
    }
    if size > 2000 {
        return Err("border dibatasi 2000 piksel".to_string());
    }
    let (w, h) = img.dimensions();
    let nw = w + size * 2;
    let nh = h + size * 2;
    crate::pipeline::check_limits(nw, nh)?;
    let mut out = ImageBuffer::from_pixel(nw, nh, Rgba(color));
    let src = img.to_rgba8();
    for (x, y, p) in src.enumerate_pixels() {
        out.put_pixel(x + size, y + size, *p);
    }
    Ok(DynamicImage::ImageRgba8(out))
}

#[allow(clippy::too_many_arguments)]
fn apply_color(
    img: DynamicImage,
    exposure: f32,
    brightness: f32,
    contrast: f32,
    saturation: f32,
    temperature: f32,
    tint: f32,
    hue: f32,
) -> DynamicImage {
    let ev = exposure.clamp(-3.0, 3.0);
    let gain = 2f32.powf(ev);
    let bright = brightness.clamp(-150.0, 150.0);
    let con = contrast.clamp(-100.0, 100.0);
    // Faktor kontras standar: -100..100 dipetakan ke 0..~4.
    let cf = (259.0 * (con + 255.0)) / (255.0 * (259.0 - con));
    let sat = 1.0 + saturation.clamp(-100.0, 200.0) / 100.0;
    let temp = temperature.clamp(-100.0, 100.0);
    let tint = tint.clamp(-100.0, 100.0);
    let hue = hue.clamp(-360.0, 360.0);
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = ImageBuffer::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let mut rgb = [0f32; 3];
        for i in 0..3 {
            let v = p[i] as f32 * gain + bright;
            rgb[i] = cf * (v - 128.0) + 128.0;
        }
        // Temperatur dan tint sesudah kontras, sebelum saturasi.
        rgb[0] += temp * 0.6 + tint * 0.25;
        rgb[1] -= tint * 0.5;
        rgb[2] += -temp * 0.6 + tint * 0.25;
        let gray = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
        for i in 0..3 {
            rgb[i] = gray + (rgb[i] - gray) * sat;
        }
        if hue != 0.0 {
            rgb = shift_hue(rgb, hue);
        }
        out.put_pixel(
            x,
            y,
            Rgba([clamp255(rgb[0]), clamp255(rgb[1]), clamp255(rgb[2]), p[3]]),
        );
    }
    DynamicImage::ImageRgba8(out)
}

/// Geser hue lewat HSV. Nilai rgb boleh di luar 0..255, dijepit dulu.
fn shift_hue(rgb: [f32; 3], degrees: f32) -> [f32; 3] {
    let r = rgb[0].clamp(0.0, 255.0) / 255.0;
    let g = rgb[1].clamp(0.0, 255.0) / 255.0;
    let b = rgb[2].clamp(0.0, 255.0) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta == 0.0 {
        return rgb;
    }
    let mut hue = if max == r {
        60.0 * (((g - b) / delta) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    hue = (hue + degrees).rem_euclid(360.0);
    let sat = delta / max.max(f32::EPSILON);
    let val = max;
    let c = val * sat;
    let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = val - c;
    let (r1, g1, b1) = match hue {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [(r1 + m) * 255.0, (g1 + m) * 255.0, (b1 + m) * 255.0]
}

/// Skala slider efek tunggal 0..100, monoton untuk semua efek.
/// amount di luar rentang (atau NaN) dijepit ke 0..100.
pub fn effect_amount_clamped(amount: f32) -> f32 {
    if amount.is_nan() {
        0.0
    } else {
        amount.clamp(0.0, 100.0)
    }
}

/// Fraksi campuran 0..1 untuk grayscale/sepia/negative/vignette.
fn effect_fraction(amount: f32) -> f32 {
    effect_amount_clamped(amount) / 100.0
}

/// Kekuatan sharpen 0..2 dari slider 0..100.
fn sharpen_strength(amount: f32) -> f32 {
    effect_amount_clamped(amount) / 50.0
}

/// Radius blur 0..25 dari slider 0..100. Nilai bukan nol selalu
/// minimal radius 1 supaya slider 1 tetap terlihat beda dari 0;
/// bawaan 70 memberi radius 18, bukan maksimum.
fn blur_radius(amount: f32) -> u32 {
    let amount = effect_amount_clamped(amount);
    if amount <= 0.0 {
        0
    } else {
        (1.0 + (amount - 1.0) * 24.0 / 99.0).round() as u32
    }
}

fn apply_effect(img: DynamicImage, kind: &str, amount: f32) -> Result<DynamicImage, String> {
    match kind {
        "sharpen" => Ok(apply_sharpen(img, sharpen_strength(amount))),
        "blur" => Ok(apply_blur(img, blur_radius(amount))),
        "grayscale" | "sepia" | "negative" | "vignette" => {
            let t = effect_fraction(amount);
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let mut out = ImageBuffer::new(w, h);
            let cx = w as f32 / 2.0;
            let cy = h as f32 / 2.0;
            let max_dist = ((cx * cx + cy * cy).sqrt()).max(1.0);
            for (x, y, p) in rgba.enumerate_pixels() {
                let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
                let target = match kind {
                    "grayscale" => {
                        let gray = 0.299 * r + 0.587 * g + 0.114 * b;
                        [gray, gray, gray]
                    }
                    "sepia" => [
                        0.393 * r + 0.769 * g + 0.189 * b,
                        0.349 * r + 0.686 * g + 0.168 * b,
                        0.272 * r + 0.534 * g + 0.131 * b,
                    ],
                    "negative" => [255.0 - r, 255.0 - g, 255.0 - b],
                    _ => {
                        // vignette: gelapkan makin ke sudut.
                        let dx = x as f32 - cx;
                        let dy = y as f32 - cy;
                        let d = (dx * dx + dy * dy).sqrt() / max_dist;
                        let factor = 1.0 - 0.85 * d * d;
                        [r * factor, g * factor, b * factor]
                    }
                };
                out.put_pixel(
                    x,
                    y,
                    Rgba([
                        clamp255(r + (target[0] - r) * t),
                        clamp255(g + (target[1] - g) * t),
                        clamp255(b + (target[2] - b) * t),
                        p[3],
                    ]),
                );
            }
            Ok(DynamicImage::ImageRgba8(out))
        }
        other => Err(format!("efek {other} tidak dikenal")),
    }
}

/// Sharpen konvolusi 3x3 manual. Alpha tidak diubah, tepi dijepit.
/// Manual dipilih sesudah audit image 0.25.5: filter3x3 DynamicImage
/// ada, tetapi ikut memfilter kanal alpha.
fn apply_sharpen(img: DynamicImage, strength: f32) -> DynamicImage {
    if strength <= 0.0 {
        return img;
    }
    let src = img.to_rgba8();
    let (w, h) = src.dimensions();
    let mut out = src.clone();
    let at = |x: i32, y: i32| -> Rgba<u8> {
        *src.get_pixel(
            x.clamp(0, w as i32 - 1) as u32,
            y.clamp(0, h as i32 - 1) as u32,
        )
    };
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let center = at(x, y);
            let mut px = center;
            for i in 0..3 {
                let neighbors = at(x - 1, y)[i] as f32
                    + at(x + 1, y)[i] as f32
                    + at(x, y - 1)[i] as f32
                    + at(x, y + 1)[i] as f32;
                let v = center[i] as f32 * (1.0 + 4.0 * strength) - neighbors * strength;
                px[i] = clamp255(v);
            }
            out.put_pixel(x as u32, y as u32, px);
        }
    }
    DynamicImage::ImageRgba8(out)
}

/// Blur kotak terpisah manual, radius piksel. Alpha tidak diubah.
fn apply_blur(img: DynamicImage, radius: u32) -> DynamicImage {
    if radius == 0 {
        return img;
    }
    let src = img.to_rgba8();
    let (w, h) = src.dimensions();
    let r = radius as i32;
    let window = (2 * r + 1) as f32;
    // Lintasan horizontal.
    let mut tmp = src.clone();
    for y in 0..h {
        for x in 0..w as i32 {
            let mut sum = [0f32; 3];
            for dx in -r..=r {
                let px = src.get_pixel((x + dx).clamp(0, w as i32 - 1) as u32, y);
                for i in 0..3 {
                    sum[i] += px[i] as f32;
                }
            }
            let mut px = *src.get_pixel(x as u32, y);
            for i in 0..3 {
                px[i] = clamp255(sum[i] / window);
            }
            tmp.put_pixel(x as u32, y, px);
        }
    }
    // Lintasan vertikal.
    let mut out = tmp.clone();
    for y in 0..h as i32 {
        for x in 0..w {
            let mut sum = [0f32; 3];
            for dy in -r..=r {
                let px = tmp.get_pixel(x, (y + dy).clamp(0, h as i32 - 1) as u32);
                for i in 0..3 {
                    sum[i] += px[i] as f32;
                }
            }
            let mut px = *tmp.get_pixel(x, y as u32);
            for i in 0..3 {
                px[i] = clamp255(sum[i] / window);
            }
            out.put_pixel(x, y as u32, px);
        }
    }
    DynamicImage::ImageRgba8(out)
}

#[allow(clippy::too_many_arguments)]
fn apply_shape(
    img: DynamicImage,
    kind: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    color: [u8; 4],
    filled: bool,
    thickness: u32,
) -> Result<DynamicImage, String> {
    let mut rgba = img.to_rgba8();
    let (iw, ih) = rgba.dimensions();
    let thick = thickness.clamp(1, 200) as i32;
    match kind {
        "rect" => {
            let (x0, x1) = (x.min(x + w), x.max(x + w));
            let (y0, y1) = (y.min(y + h), y.max(y + h));
            for py in y0..y1 {
                for px in x0..x1 {
                    let edge = px - x0 < thick
                        || x1 - 1 - px < thick
                        || py - y0 < thick
                        || y1 - 1 - py < thick;
                    if filled || edge {
                        crate::draw::blend_pixel(&mut rgba, px, py, color, 1.0);
                    }
                }
            }
        }
        "ellipse" => {
            let (x0, x1) = (x.min(x + w), x.max(x + w));
            let (y0, y1) = (y.min(y + h), y.max(y + h));
            let cx = (x0 + x1) as f32 / 2.0;
            let cy = (y0 + y1) as f32 / 2.0;
            let rx = ((x1 - x0) as f32 / 2.0).max(0.5);
            let ry = ((y1 - y0) as f32 / 2.0).max(0.5);
            for py in y0..y1 {
                for px in x0..x1 {
                    let nx = (px as f32 + 0.5 - cx) / rx;
                    let ny = (py as f32 + 0.5 - cy) / ry;
                    let d = nx * nx + ny * ny;
                    if d > 1.0 {
                        continue;
                    }
                    if filled {
                        crate::draw::blend_pixel(&mut rgba, px, py, color, 1.0);
                    } else {
                        let inner_rx = (rx - thick as f32).max(0.5);
                        let inner_ry = (ry - thick as f32).max(0.5);
                        let ix = (px as f32 + 0.5 - cx) / inner_rx;
                        let iy = (py as f32 + 0.5 - cy) / inner_ry;
                        if ix * ix + iy * iy >= 1.0 {
                            crate::draw::blend_pixel(&mut rgba, px, py, color, 1.0);
                        }
                    }
                }
            }
        }
        "line" => {
            // Garis dari (x,y) ke (x+w,y+h), cap lingkaran tebal.
            let (x2, y2) = (x + w, y + h);
            let dist = (((x2 - x) as f32).powi(2) + ((y2 - y) as f32).powi(2)).sqrt();
            let steps = (dist.ceil() as i32).max(1);
            let rad = (thick / 2).max(0);
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                let cx = (x as f32 + (x2 - x) as f32 * t).round() as i32;
                let cy = (y as f32 + (y2 - y) as f32 * t).round() as i32;
                for dy in -rad..=rad {
                    for dx in -rad..=rad {
                        if dx * dx + dy * dy <= rad * rad {
                            crate::draw::blend_pixel(&mut rgba, cx + dx, cy + dy, color, 1.0);
                        }
                    }
                }
            }
        }
        other => return Err(format!("bentuk {other} tidak dikenal")),
    }
    let _ = (iw, ih);
    Ok(DynamicImage::ImageRgba8(rgba))
}

fn apply_mosaic(img: DynamicImage, x: i32, y: i32, w: u32, h: u32, block: u32) -> DynamicImage {
    let src = img.to_rgba8();
    let mut out = src.clone();
    let (iw, ih) = src.dimensions();
    let block = block.clamp(2, 512) as i32;
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w as i32).min(iw as i32);
    let y1 = (y + h as i32).min(ih as i32);
    let mut by = y0;
    while by < y1 {
        let mut bx = x0;
        while bx < x1 {
            let ex = (bx + block).min(x1);
            let ey = (by + block).min(y1);
            let mut sum = [0u64; 4];
            let mut count = 0u64;
            for py in by..ey {
                for px in bx..ex {
                    let p = src.get_pixel(px as u32, py as u32);
                    for i in 0..4 {
                        sum[i] += p[i] as u64;
                    }
                    count += 1;
                }
            }
            if count > 0 {
                let avg = Rgba([
                    (sum[0] / count) as u8,
                    (sum[1] / count) as u8,
                    (sum[2] / count) as u8,
                    (sum[3] / count) as u8,
                ]);
                for py in by..ey {
                    for px in bx..ex {
                        out.put_pixel(px as u32, py as u32, avg);
                    }
                }
            }
            bx += block;
        }
        by += block;
    }
    DynamicImage::ImageRgba8(out)
}

/// Brush sederhana: lingkaran lunak di sepanjang titik stroke.
/// Bekerja pada gambar tahap resep ini; koordinat dari UI sudah
/// dikonversi ke koordinat gambar asli oleh UI.
fn apply_brush(
    img: DynamicImage,
    points: &[[f32; 2]],
    radius: f32,
    color: [u8; 3],
    opacity: f32,
) -> DynamicImage {
    let r = radius.clamp(1.0, 500.0);
    let op = opacity.clamp(0.0, 1.0);
    let mut rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    // Sisipkan titik antara supaya stroke cepat tetap menyambung.
    let mut stamps: Vec<[f32; 2]> = Vec::new();
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let dist = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let steps = (dist / (r * 0.4).max(1.0)).ceil() as usize;
        for s in 0..steps.max(1) {
            let t = s as f32 / steps.max(1) as f32;
            stamps.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    if let Some(last) = points.last() {
        stamps.push(*last);
    }
    let ri = r.ceil() as i32;
    for c in stamps {
        let cx = c[0].round() as i32;
        let cy = c[1].round() as i32;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let px = cx + dx;
                let py = cy + dy;
                if px < 0 || py < 0 || px >= w as i32 || py >= h as i32 {
                    continue;
                }
                let d = ((dx * dx + dy * dy) as f32).sqrt() / r;
                if d > 1.0 {
                    continue;
                }
                // Tepi lunak: alpha turun di 30 persen terluar.
                let falloff = if d < 0.7 { 1.0 } else { (1.0 - d) / 0.3 };
                let a = op * falloff;
                let p = rgba.get_pixel_mut(px as u32, py as u32);
                for i in 0..3 {
                    p[i] = clamp255(p[i] as f32 * (1.0 - a) + color[i] as f32 * a);
                }
                p[3] = clamp255(p[3] as f32 * (1.0 - a) + 255.0 * a);
            }
        }
    }
    DynamicImage::ImageRgba8(rgba)
}


fn apply_straighten(img: DynamicImage, angle_deg: f32) -> DynamicImage {
    let angle = angle_deg.clamp(-15.0, 15.0);
    if angle.abs() < 0.01 { return img; }
    let src = img.to_rgba8();
    let (w, h) = src.dimensions();
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let rad = (-angle).to_radians();
    let (sin, cos) = rad.sin_cos();
    let mut out = image::RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - cx; let dy = y as f32 - cy;
            let sx = cx + dx * cos - dy * sin;
            let sy = cy + dx * sin + dy * cos;
            // bilinear, di luar gambar transparan
            let x0 = sx.floor() as i32; let y0 = sy.floor() as i32;
            let fx = sx - x0 as f32; let fy = sy - y0 as f32;
            let mut acc = [0f32; 4];
            for (ox, oy, weight) in [(0,0,(1.0-fx)*(1.0-fy)),(1,0,fx*(1.0-fy)),(0,1,(1.0-fx)*fy),(1,1,fx*fy)] {
                let px = x0 + ox; let py = y0 + oy;
                if px >= 0 && py >= 0 && (px as u32) < w && (py as u32) < h {
                    let p = src.get_pixel(px as u32, py as u32).0;
                    for c in 0..4 { acc[c] += p[c] as f32 * weight; }
                }
            }
            out.put_pixel(x, y, image::Rgba([clamp255(acc[0]), clamp255(acc[1]), clamp255(acc[2]), clamp255(acc[3])]));
        }
    }
    DynamicImage::ImageRgba8(out)
}

fn apply_auto_enhance(img: DynamicImage, amount: f32) -> DynamicImage {
    let k = (amount.clamp(0.0, 100.0)) / 100.0;
    if k <= 0.0 { return img; }
    let mut rgba = img.to_rgba8();
    // persentil luminance 1% dan 99% dari sampel
    let mut hist = [0u64; 256];
    let mut total = 0u64;
    for p in rgba.pixels().step_by(7) {
        let lum = (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) as usize;
        hist[lum.min(255)] += 1; total += 1;
    }
    if total == 0 { return DynamicImage::ImageRgba8(rgba); }
    let pct = |q: f64| -> f32 {
        let target = (total as f64 * q) as u64; let mut seen = 0u64;
        for (i, n) in hist.iter().enumerate() { seen += n; if seen >= target { return i as f32; } }
        255.0
    };
    let lo = pct(0.01); let hi = pct(0.99).max(lo + 1.0);
    let sat = 1.0 + 0.25 * k;
    for p in rgba.pixels_mut() {
        let mut rgb = [0f32; 3];
        for c in 0..3 {
            let stretched = ((p[c] as f32 - lo) * 255.0 / (hi - lo)).clamp(0.0, 255.0);
            rgb[c] = p[c] as f32 + (stretched - p[c] as f32) * k;
        }
        let gray = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
        for c in 0..3 { p[c] = clamp255(gray + (rgb[c] - gray) * sat); }
    }
    DynamicImage::ImageRgba8(rgba)
}

fn apply_cutout(img: DynamicImage, points: &[[f32; 2]]) -> Result<DynamicImage, String> {
    if points.len() < 3 { return Err("Cut Out perlu minimal 3 titik".to_string()); }
    let mut rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    for y in 0..h {
        for x in 0..w {
            // ray casting
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut inside = false;
            let mut j = points.len() - 1;
            for i in 0..points.len() {
                let (xi, yi) = (points[i][0], points[i][1]);
                let (xj, yj) = (points[j][0], points[j][1]);
                if (yi > py) != (yj > py) {
                    let xint = xi + (py - yi) * (xj - xi) / (yj - yi);
                    if px < xint { inside = !inside; }
                }
                j = i;
            }
            if !inside { rgba.get_pixel_mut(x, y)[3] = 0; }
        }
    }
    Ok(DynamicImage::ImageRgba8(rgba))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::{encode_image, sha256_hex};

    fn sample() -> DynamicImage {
        let mut buf = ImageBuffer::new(64, 48);
        for (x, y, p) in buf.enumerate_pixels_mut() {
            *p = Rgba([(x * 4) as u8, (y * 5) as u8, 128, 255]);
        }
        DynamicImage::ImageRgba8(buf)
    }

    fn recipe(ops: Vec<Op>) -> Recipe {
        Recipe {
            version: RECIPE_VERSION,
            ops,
        }
    }

    #[test]
    fn resep_deterministik_hash_sama() {
        let recipe = recipe(vec![
            Op::Rotate {
                deg: 90,
                enabled: true,
            },
            Op::Color {
                exposure: 0.5,
                brightness: 10.0,
                contrast: 20.0,
                saturation: -30.0,
                temperature: 20.0,
                tint: -10.0,
                hue: 15.0,
                enabled: true,
            },
            Op::Brush {
                points: vec![[5.0, 5.0], [30.0, 20.0]],
                radius: 6.0,
                color: [245, 197, 24],
                opacity: 0.8,
                enabled: true,
            },
            Op::Crop {
                x: 2,
                y: 2,
                w: 30,
                h: 30,
                enabled: true,
            },
        ]);
        let a = apply_recipe(&sample(), &recipe).unwrap();
        let b = apply_recipe(&sample(), &recipe).unwrap();
        let ea = encode_image(&a, "png", 90).unwrap();
        let eb = encode_image(&b, "png", 90).unwrap();
        assert_eq!(sha256_hex(&ea), sha256_hex(&eb));
        assert_eq!(a.dimensions(), (30, 30));
    }

    #[test]
    fn crop_di_luar_gambar_gagal() {
        let recipe = recipe(vec![Op::Crop {
            x: 999,
            y: 0,
            w: 10,
            h: 10,
            enabled: true,
        }]);
        assert!(apply_recipe(&sample(), &recipe).is_err());
    }

    #[test]
    fn op_lama_tanpa_enabled_terbaca() {
        // JSON persis gaya UI spike 0.1.1: tanpa enabled, Color
        // tanpa temperature/tint/hue.
        let json = r#"{"version":1,"ops":[
            {"type":"rotate","deg":90},
            {"type":"color","exposure":0.5,"brightness":10,"contrast":20,"saturation":-30},
            {"type":"crop","x":2,"y":2,"w":30,"h":30},
            {"type":"brush","points":[[5,5],[30,20]],"radius":6,"color":[245,197,24],"opacity":0.8}
        ]}"#;
        let parsed: Recipe = serde_json::from_str(json).unwrap();
        assert!(parsed.ops.iter().all(|op| op.enabled()));
        let out = apply_recipe(&sample(), &parsed).unwrap();
        assert_eq!(out.dimensions(), (30, 30));
    }

    #[test]
    fn op_baru_dan_enabled_false() {
        let json = r##"{"version":1,"ops":[
            {"type":"flip","horizontal":true},
            {"type":"border","size":4,"color":"#ff0000"},
            {"type":"effect","kind":"grayscale","amount":1,"enabled":false},
            {"type":"text","text":"HI","x":2,"y":2,"size":14,"color":"#ffffff"},
            {"type":"shape","kind":"ellipse","x":40,"y":30,"w":16,"h":12,"color":[0,255,0],"filled":true},
            {"type":"mosaic","x":0,"y":40,"w":32,"h":16,"block":8}
        ]}"##;
        let parsed: Recipe = serde_json::from_str(json).unwrap();
        let out = apply_recipe(&sample(), &parsed).unwrap();
        // Border 4 memperbesar 64x48 menjadi 72x56.
        assert_eq!(out.dimensions(), (72, 56));
        // Grayscale mati: piksel tengah tetap berwarna.
        let rgba = out.to_rgba8();
        let center = rgba.get_pixel(36, 28);
        assert!(center[0] != center[1] || center[1] != center[2]);
        // Border merah di pojok.
        assert_eq!(rgba.get_pixel(0, 0).0, [255, 0, 0, 255]);
    }

    #[test]
    fn efek_deterministik() {
        for (kind, amount) in [
            ("grayscale", 100.0),
            ("sepia", 80.0),
            ("negative", 100.0),
            ("sharpen", 50.0),
            ("blur", 30.0),
            ("vignette", 90.0),
        ] {
            let r = recipe(vec![Op::Effect {
                kind: kind.to_string(),
                amount,
                enabled: true,
            }]);
            let a = apply_recipe(&sample(), &r).unwrap();
            let b = apply_recipe(&sample(), &r).unwrap();
            assert_eq!(
                sha256_hex(&encode_image(&a, "png", 90).unwrap()),
                sha256_hex(&encode_image(&b, "png", 90).unwrap()),
                "efek {kind} tidak deterministik"
            );
            assert_eq!(a.dimensions(), (64, 48));
        }
        // Grayscale penuh: r sama g sama b.
        let gray = apply_recipe(
            &sample(),
            &recipe(vec![Op::Effect {
                kind: "grayscale".to_string(),
                amount: 100.0,
                enabled: true,
            }]),
        )
        .unwrap()
        .to_rgba8();
        let p = gray.get_pixel(10, 10);
        assert_eq!(p[0], p[1]);
        assert_eq!(p[1], p[2]);
        // Negative 100 membalik nilai penuh.
        let neg = apply_recipe(
            &sample(),
            &recipe(vec![Op::Effect {
                kind: "negative".to_string(),
                amount: 100.0,
                enabled: true,
            }]),
        )
        .unwrap()
        .to_rgba8();
        assert_eq!(neg.get_pixel(0, 0)[2], 255 - 128);
        // Efek tidak dikenal gagal jelas.
        assert!(apply_recipe(
            &sample(),
            &recipe(vec![Op::Effect {
                kind: "ajaib".to_string(),
                amount: 1.0,
                enabled: true,
            }])
        )
        .is_err());
    }

    #[test]
    fn skala_efek_0_100_monoton() {
        // Pemetaan slider ke parameter internal.
        assert_eq!(effect_fraction(0.0), 0.0);
        assert_eq!(effect_fraction(1.0), 0.01);
        assert_eq!(effect_fraction(50.0), 0.5);
        assert_eq!(effect_fraction(100.0), 1.0);
        assert_eq!(sharpen_strength(0.0), 0.0);
        assert_eq!(sharpen_strength(50.0), 1.0);
        assert_eq!(sharpen_strength(100.0), 2.0);
        assert_eq!(blur_radius(0.0), 0);
        assert_eq!(blur_radius(1.0), 1);
        assert_eq!(blur_radius(50.0), 13);
        assert_eq!(blur_radius(70.0), 18); // bawaan slider, bukan maks
        assert_eq!(blur_radius(100.0), 25);
        // Di luar rentang dijepit, NaN menjadi 0.
        assert_eq!(effect_fraction(-5.0), 0.0);
        assert_eq!(effect_fraction(500.0), 1.0);
        assert_eq!(blur_radius(f32::NAN), 0);
        // Seluruh rentang monoton tidak turun.
        let mut prev = (0.0f32, 0.0f32, 0u32);
        for amount in 0..=100 {
            let cur = (
                effect_fraction(amount as f32),
                sharpen_strength(amount as f32),
                blur_radius(amount as f32),
            );
            assert!(cur.0 >= prev.0 && cur.1 >= prev.1 && cur.2 >= prev.2);
            prev = cur;
        }

        let effect = |img: &DynamicImage, kind: &str, amount: f32| {
            apply_recipe(
                img,
                &recipe(vec![Op::Effect {
                    kind: kind.to_string(),
                    amount,
                    enabled: true,
                }]),
            )
            .unwrap()
            .to_rgba8()
        };
        // Efek campuran: jarak total dari asli naik monoton,
        // 0 identik, 1 kecil tapi bukan nol, 100 paling jauh.
        let base = sample().to_rgba8();
        for kind in ["grayscale", "sepia", "negative", "vignette"] {
            let mut distances = Vec::new();
            for amount in [0.0, 1.0, 50.0, 100.0] {
                let out = effect(&sample(), kind, amount);
                let dist: u64 = out
                    .pixels()
                    .zip(base.pixels())
                    .map(|(a, b)| {
                        (0..3)
                            .map(|i| (a[i] as i32 - b[i] as i32).unsigned_abs() as u64)
                            .sum::<u64>()
                    })
                    .sum();
                distances.push(dist);
            }
            assert_eq!(distances[0], 0, "{kind} amount 0 harus identik");
            assert!(distances[1] > 0, "{kind} amount 1 harus terasa");
            assert!(
                distances[1] < distances[2] && distances[2] < distances[3],
                "{kind} tidak monoton: {distances:?}"
            );
        }
        // Sharpen menaikkan kontras tepi, blur menurunkannya,
        // keduanya monoton pada batas 0/1/50/100.
        let mut edge = ImageBuffer::new(64, 16);
        for (x, _, p) in edge.enumerate_pixels_mut() {
            let v = if x < 32 { 100 } else { 160 };
            *p = Rgba([v, v, v, 255]);
        }
        let edge = DynamicImage::ImageRgba8(edge);
        let contrast = |kind: &str, amount: f32| {
            let out = effect(&edge, kind, amount);
            out.get_pixel(32, 8)[0] as i32 - out.get_pixel(31, 8)[0] as i32
        };
        let sharp: Vec<i32> = [0.0, 1.0, 50.0, 100.0]
            .iter()
            .map(|a| contrast("sharpen", *a))
            .collect();
        assert_eq!(sharp[0], 60);
        assert!(sharp[0] < sharp[1] && sharp[1] < sharp[2] && sharp[2] < sharp[3], "sharpen {sharp:?}");
        let blurred: Vec<i32> = [0.0, 1.0, 50.0, 100.0]
            .iter()
            .map(|a| contrast("blur", *a))
            .collect();
        assert_eq!(blurred[0], 60);
        assert!(
            blurred[0] > blurred[1] && blurred[1] > blurred[2] && blurred[2] >= blurred[3],
            "blur {blurred:?}"
        );
    }

    #[test]
    fn warna_lanjutan_mengubah_piksel() {
        let base = sample().to_rgba8();
        let warm = apply_recipe(
            &sample(),
            &recipe(vec![Op::Color {
                exposure: 0.0,
                brightness: 0.0,
                contrast: 0.0,
                saturation: 0.0,
                temperature: 100.0,
                tint: 0.0,
                hue: 0.0,
                enabled: true,
            }]),
        )
        .unwrap()
        .to_rgba8();
        assert!(warm.get_pixel(10, 10)[0] > base.get_pixel(10, 10)[0]);
        assert!(warm.get_pixel(10, 10)[2] < base.get_pixel(10, 10)[2]);
        let shifted = apply_recipe(
            &sample(),
            &recipe(vec![Op::Color {
                exposure: 0.0,
                brightness: 0.0,
                contrast: 0.0,
                saturation: 0.0,
                temperature: 0.0,
                tint: 0.0,
                hue: 120.0,
                enabled: true,
            }]),
        )
        .unwrap()
        .to_rgba8();
        assert_ne!(shifted.get_pixel(30, 10).0, base.get_pixel(30, 10).0);
    }

    #[test]
    fn luruskan_auto_cutout() {
        let img = sample();
        let straight = apply_recipe(&img, &recipe(vec![Op::Straighten { angle: 5.0, enabled: true }])).unwrap();
        assert_eq!(straight.dimensions(), img.dimensions());
        let auto = apply_recipe(&img, &recipe(vec![Op::AutoEnhance { amount: 100.0, enabled: true }])).unwrap().to_rgba8();
        assert_ne!(auto.get_pixel(10, 10).0, img.to_rgba8().get_pixel(10, 10).0);
        let cut = apply_recipe(&img, &recipe(vec![Op::CutOut {
            points: vec![[5.0, 5.0], [20.0, 5.0], [20.0, 20.0], [5.0, 20.0]], enabled: true,
        }])).unwrap().to_rgba8();
        assert_eq!(cut.get_pixel(10, 10)[3], 255);
        assert_eq!(cut.get_pixel(1, 1)[3], 0);
        assert!(apply_recipe(&img, &recipe(vec![Op::CutOut { points: vec![[0.0,0.0],[1.0,1.0]], enabled: true }])).is_err());
    }
}
