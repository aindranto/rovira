//! Resep edit berversi. Render final selalu dihitung ulang dari
//! sumber asli dan resep yang sama, jadi ekspor deterministik.
//! Undo/redo menyimpan salinan resep, bukan bitmap penuh.

use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};
use serde::{Deserialize, Serialize};

pub const RECIPE_VERSION: u32 = 1;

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
    Rotate { deg: i32 },
    Crop { x: u32, y: u32, w: u32, h: u32 },
    Resize { w: u32, h: u32 },
    Color {
        exposure: f32,
        brightness: f32,
        contrast: f32,
        saturation: f32,
    },
    Brush {
        /// Titik dalam koordinat gambar pada tahap resep ini.
        points: Vec<[f32; 2]>,
        radius: f32,
        color: [u8; 3],
        opacity: f32,
    },
}

pub fn apply_recipe(source: &DynamicImage, recipe: &Recipe) -> Result<DynamicImage, String> {
    if recipe.version != RECIPE_VERSION {
        return Err(format!("versi resep {} tidak dikenal", recipe.version));
    }
    let mut img = source.clone();
    for op in &recipe.ops {
        img = apply_op(img, op)?;
    }
    Ok(img)
}

fn apply_op(img: DynamicImage, op: &Op) -> Result<DynamicImage, String> {
    match op {
        Op::Rotate { deg } => {
            let d = ((deg % 360) + 360) % 360;
            Ok(match d {
                0 => img,
                90 => img.rotate90(),
                180 => img.rotate180(),
                270 => img.rotate270(),
                _ => return Err("rotate spike hanya kelipatan 90 derajat".to_string()),
            })
        }
        Op::Crop { x, y, w, h } => {
            let (iw, ih) = img.dimensions();
            if *w == 0 || *h == 0 || *x >= iw || *y >= ih {
                return Err("area crop di luar gambar".to_string());
            }
            let cw = (*w).min(iw - *x);
            let ch = (*h).min(ih - *y);
            Ok(img.crop_imm(*x, *y, cw, ch))
        }
        Op::Resize { w, h } => {
            if *w == 0 || *h == 0 {
                return Err("ukuran resize nol".to_string());
            }
            crate::pipeline::check_limits(*w, *h)?;
            Ok(img.resize_exact(*w, *h, image::imageops::FilterType::Triangle))
        }
        Op::Color {
            exposure,
            brightness,
            contrast,
            saturation,
        } => Ok(apply_color(img, *exposure, *brightness, *contrast, *saturation)),
        Op::Brush {
            points,
            radius,
            color,
            opacity,
        } => Ok(apply_brush(img, points, *radius, *color, *opacity)),
    }
}

fn clamp255(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn apply_color(
    img: DynamicImage,
    exposure: f32,
    brightness: f32,
    contrast: f32,
    saturation: f32,
) -> DynamicImage {
    let ev = exposure.clamp(-3.0, 3.0);
    let gain = 2f32.powf(ev);
    let bright = brightness.clamp(-150.0, 150.0);
    let con = contrast.clamp(-100.0, 100.0);
    // Faktor kontras standar: -100..100 dipetakan ke 0..~4.
    let cf = (259.0 * (con + 255.0)) / (255.0 * (259.0 - con));
    let sat = 1.0 + saturation.clamp(-100.0, 200.0) / 100.0;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = ImageBuffer::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let mut rgb = [0f32; 3];
        for i in 0..3 {
            let v = p[i] as f32 * gain + bright;
            rgb[i] = cf * (v - 128.0) + 128.0;
        }
        let gray = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
        for i in 0..3 {
            rgb[i] = gray + (rgb[i] - gray) * sat;
        }
        out.put_pixel(
            x,
            y,
            Rgba([clamp255(rgb[0]), clamp255(rgb[1]), clamp255(rgb[2]), p[3]]),
        );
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

    #[test]
    fn resep_deterministik_hash_sama() {
        let recipe = Recipe {
            version: RECIPE_VERSION,
            ops: vec![
                Op::Rotate { deg: 90 },
                Op::Color {
                    exposure: 0.5,
                    brightness: 10.0,
                    contrast: 20.0,
                    saturation: -30.0,
                },
                Op::Brush {
                    points: vec![[5.0, 5.0], [30.0, 20.0]],
                    radius: 6.0,
                    color: [245, 197, 24],
                    opacity: 0.8,
                },
                Op::Crop {
                    x: 2,
                    y: 2,
                    w: 30,
                    h: 30,
                },
            ],
        };
        let a = apply_recipe(&sample(), &recipe).unwrap();
        let b = apply_recipe(&sample(), &recipe).unwrap();
        let ea = encode_image(&a, "png", 90).unwrap();
        let eb = encode_image(&b, "png", 90).unwrap();
        assert_eq!(sha256_hex(&ea), sha256_hex(&eb));
        assert_eq!(a.dimensions(), (30, 30));
    }

    #[test]
    fn crop_di_luar_gambar_gagal() {
        let recipe = Recipe {
            version: RECIPE_VERSION,
            ops: vec![Op::Crop {
                x: 999,
                y: 0,
                w: 10,
                h: 10,
            }],
        };
        assert!(apply_recipe(&sample(), &recipe).is_err());
    }
}
