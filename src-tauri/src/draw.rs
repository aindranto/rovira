//! Gambar teks bitmap 5x7 orisinal dan bantu campur warna.
//! Tidak ada font eksternal. Huruf kecil punya bentuk sendiri
//! (x-height, ascender, descender), dan aksen Latin-1 dasar
//! (grave, acute, circumflex, diaeresis, tilde, cedilla) untuk
//! aeiouy/n/c huruf kecil dan kapital digambar sebagai tanda
//! aksen di atas huruf dasar. Karakter di luar tabel menjadi
//! kotak.

use image::{ImageBuffer, Rgba};

pub type Rgba8 = ImageBuffer<Rgba<u8>, Vec<u8>>;

fn glyph(c: char) -> [&'static str; 7] {
    match c {
        'A' => [
            "01110", "10001", "10001", "11111", "10001", "10001", "10001",
        ],
        'B' => [
            "11110", "10001", "10001", "11110", "10001", "10001", "11110",
        ],
        'C' => [
            "01110", "10001", "10000", "10000", "10000", "10001", "01110",
        ],
        'D' => [
            "11100", "10010", "10001", "10001", "10001", "10010", "11100",
        ],
        'E' => [
            "11111", "10000", "10000", "11110", "10000", "10000", "11111",
        ],
        'F' => [
            "11111", "10000", "10000", "11110", "10000", "10000", "10000",
        ],
        'G' => [
            "01110", "10001", "10000", "10111", "10001", "10001", "01111",
        ],
        'H' => [
            "10001", "10001", "10001", "11111", "10001", "10001", "10001",
        ],
        'I' => [
            "01110", "00100", "00100", "00100", "00100", "00100", "01110",
        ],
        'J' => [
            "00111", "00010", "00010", "00010", "00010", "10010", "01100",
        ],
        'K' => [
            "10001", "10010", "10100", "11000", "10100", "10010", "10001",
        ],
        'L' => [
            "10000", "10000", "10000", "10000", "10000", "10000", "11111",
        ],
        'M' => [
            "10001", "11011", "10101", "10101", "10001", "10001", "10001",
        ],
        'N' => [
            "10001", "11001", "10101", "10011", "10001", "10001", "10001",
        ],
        'O' => [
            "01110", "10001", "10001", "10001", "10001", "10001", "01110",
        ],
        'P' => [
            "11110", "10001", "10001", "11110", "10000", "10000", "10000",
        ],
        'Q' => [
            "01110", "10001", "10001", "10001", "10101", "10010", "01101",
        ],
        'R' => [
            "11110", "10001", "10001", "11110", "10100", "10010", "10001",
        ],
        'S' => [
            "01111", "10000", "10000", "01110", "00001", "00001", "11110",
        ],
        'T' => [
            "11111", "00100", "00100", "00100", "00100", "00100", "00100",
        ],
        'U' => [
            "10001", "10001", "10001", "10001", "10001", "10001", "01110",
        ],
        'V' => [
            "10001", "10001", "10001", "10001", "10001", "01010", "00100",
        ],
        'W' => [
            "10001", "10001", "10001", "10101", "10101", "10101", "01010",
        ],
        'X' => [
            "10001", "01010", "00100", "00100", "00100", "01010", "10001",
        ],
        'Y' => [
            "10001", "10001", "01010", "00100", "00100", "00100", "00100",
        ],
        'Z' => [
            "11111", "00001", "00010", "00100", "01000", "10000", "11111",
        ],

        'a' => [
            "00000", "00000", "01110", "00001", "01111", "10001", "01111",
        ],
        'b' => [
            "10000", "10000", "10110", "11001", "10001", "10001", "11110",
        ],
        'c' => [
            "00000", "00000", "01110", "10000", "10000", "10001", "01110",
        ],
        'd' => [
            "00001", "00001", "01101", "10011", "10001", "10001", "01111",
        ],
        'e' => [
            "00000", "00000", "01110", "10001", "11111", "10000", "01110",
        ],
        'f' => [
            "00110", "01001", "01000", "11110", "01000", "01000", "01000",
        ],
        'g' => [
            "00000", "00000", "01111", "10001", "01111", "00001", "01110",
        ],
        'h' => [
            "10000", "10000", "10110", "11001", "10001", "10001", "10001",
        ],
        'i' => [
            "00100", "00000", "01100", "00100", "00100", "00100", "01110",
        ],
        'j' => [
            "00010", "00000", "00110", "00010", "00010", "10010", "01100",
        ],
        'k' => [
            "10000", "10000", "10010", "10100", "11000", "10100", "10010",
        ],
        'l' => [
            "01100", "00100", "00100", "00100", "00100", "00100", "01110",
        ],
        'm' => [
            "00000", "00000", "11010", "10101", "10101", "10101", "10101",
        ],
        'n' => [
            "00000", "00000", "10110", "11001", "10001", "10001", "10001",
        ],
        'o' => [
            "00000", "00000", "01110", "10001", "10001", "10001", "01110",
        ],
        'p' => [
            "00000", "00000", "11110", "10001", "11110", "10000", "10000",
        ],
        'q' => [
            "00000", "00000", "01101", "10011", "01111", "00001", "00011",
        ],
        'r' => [
            "00000", "00000", "10110", "11001", "10000", "10000", "10000",
        ],
        's' => [
            "00000", "00000", "01111", "10000", "01110", "00001", "11110",
        ],
        't' => [
            "00100", "00100", "11110", "00100", "00100", "00101", "00010",
        ],
        'u' => [
            "00000", "00000", "10001", "10001", "10001", "10011", "01101",
        ],
        'v' => [
            "00000", "00000", "10001", "10001", "10001", "01010", "00100",
        ],
        'w' => [
            "00000", "00000", "10001", "10001", "10101", "10101", "01010",
        ],
        'x' => [
            "00000", "00000", "10001", "01010", "00100", "01010", "10001",
        ],
        'y' => [
            "00000", "00000", "10001", "10001", "01111", "00001", "01110",
        ],
        'z' => [
            "00000", "00000", "11111", "00010", "00100", "01000", "11111",
        ],
        '0' => [
            "01110", "10001", "10011", "10101", "11001", "10001", "01110",
        ],
        '1' => [
            "00100", "01100", "00100", "00100", "00100", "00100", "01110",
        ],
        '2' => [
            "01110", "10001", "00001", "00110", "01000", "10000", "11111",
        ],
        '3' => [
            "11111", "00010", "00100", "00010", "00001", "10001", "01110",
        ],
        '4' => [
            "00010", "00110", "01010", "10010", "11111", "00010", "00010",
        ],
        '5' => [
            "11111", "10000", "11110", "00001", "00001", "10001", "01110",
        ],
        '6' => [
            "00110", "01000", "10000", "11110", "10001", "10001", "01110",
        ],
        '7' => [
            "11111", "00001", "00010", "00100", "01000", "01000", "01000",
        ],
        '8' => [
            "01110", "10001", "10001", "01110", "10001", "10001", "01110",
        ],
        '9' => [
            "01110", "10001", "10001", "01111", "00001", "00010", "01100",
        ],
        ' ' => [
            "00000", "00000", "00000", "00000", "00000", "00000", "00000",
        ],
        '.' => [
            "00000", "00000", "00000", "00000", "00000", "01100", "01100",
        ],
        ',' => [
            "00000", "00000", "00000", "00000", "01100", "00100", "01000",
        ],
        '-' => [
            "00000", "00000", "00000", "01110", "00000", "00000", "00000",
        ],
        '_' => [
            "00000", "00000", "00000", "00000", "00000", "00000", "11111",
        ],
        '(' => [
            "00010", "00100", "01000", "01000", "01000", "00100", "00010",
        ],
        ')' => [
            "01000", "00100", "00010", "00010", "00010", "00100", "01000",
        ],
        '[' => [
            "01110", "01000", "01000", "01000", "01000", "01000", "01110",
        ],
        ']' => [
            "01110", "00010", "00010", "00010", "00010", "00010", "01110",
        ],
        '/' => [
            "00001", "00001", "00010", "00100", "01000", "10000", "10000",
        ],
        '\\' => [
            "10000", "10000", "01000", "00100", "00010", "00001", "00001",
        ],
        ':' => [
            "00000", "01100", "01100", "00000", "01100", "01100", "00000",
        ],
        '+' => [
            "00000", "00100", "00100", "01110", "00100", "00100", "00000",
        ],
        '#' => [
            "01010", "01010", "11111", "01010", "11111", "01010", "01010",
        ],
        '@' => [
            "01110", "10001", "10111", "10101", "10110", "10000", "01110",
        ],
        '!' => [
            "00100", "00100", "00100", "00100", "00100", "00000", "00100",
        ],
        '?' => [
            "01110", "10001", "00001", "00110", "00100", "00000", "00100",
        ],
        '\'' => [
            "00100", "00100", "01000", "00000", "00000", "00000", "00000",
        ],
        '&' => [
            "01100", "10010", "10100", "01000", "10101", "10010", "01101",
        ],
        '%' => [
            "11001", "11010", "00010", "00100", "01000", "01011", "10011",
        ],
        '*' => [
            "00000", "10101", "01110", "10101", "00000", "00000", "00000",
        ],
        '=' => [
            "00000", "00000", "11111", "00000", "11111", "00000", "00000",
        ],
        _ => [
            "11111", "10001", "10001", "10001", "10001", "10001", "11111",
        ],
    }
}


#[derive(Clone, Copy, PartialEq)]
enum Accent {
    Grave,
    Acute,
    Circumflex,
    Diaeresis,
    Tilde,
    Cedilla,
}

/// Urai huruf beraksen Latin-1 dasar menjadi huruf dasar + aksen.
fn decompose(c: char) -> Option<(char, Accent)> {
    use Accent::*;
    Some(match c {
        'à' => ('a', Grave), 'á' => ('a', Acute), 'â' => ('a', Circumflex), 'ä' => ('a', Diaeresis),
        'è' => ('e', Grave), 'é' => ('e', Acute), 'ê' => ('e', Circumflex), 'ë' => ('e', Diaeresis),
        'ì' => ('i', Grave), 'í' => ('i', Acute), 'î' => ('i', Circumflex), 'ï' => ('i', Diaeresis),
        'ò' => ('o', Grave), 'ó' => ('o', Acute), 'ô' => ('o', Circumflex), 'ö' => ('o', Diaeresis),
        'ù' => ('u', Grave), 'ú' => ('u', Acute), 'û' => ('u', Circumflex), 'ü' => ('u', Diaeresis),
        'ý' => ('y', Acute), 'ÿ' => ('y', Diaeresis),
        'ñ' => ('n', Tilde), 'ç' => ('c', Cedilla),
        'À' => ('A', Grave), 'Á' => ('A', Acute), 'Â' => ('A', Circumflex), 'Ä' => ('A', Diaeresis),
        'È' => ('E', Grave), 'É' => ('E', Acute), 'Ê' => ('E', Circumflex), 'Ë' => ('E', Diaeresis),
        'Ì' => ('I', Grave), 'Í' => ('I', Acute), 'Î' => ('I', Circumflex), 'Ï' => ('I', Diaeresis),
        'Ò' => ('O', Grave), 'Ó' => ('O', Acute), 'Ô' => ('O', Circumflex), 'Ö' => ('O', Diaeresis),
        'Ù' => ('U', Grave), 'Ú' => ('U', Acute), 'Û' => ('U', Circumflex), 'Ü' => ('U', Diaeresis),
        'Ý' => ('Y', Acute), 'Ÿ' => ('Y', Diaeresis),
        'Ñ' => ('N', Tilde), 'Ç' => ('C', Cedilla),
        _ => return None,
    })
}

fn accent_rows(accent: Accent) -> [u8; 2] {
    match accent {
        Accent::Grave => [0b01000, 0b00100],
        Accent::Acute => [0b00010, 0b00100],
        Accent::Circumflex => [0b00100, 0b01010],
        Accent::Diaeresis => [0b00000, 0b01010],
        Accent::Tilde => [0b00110, 0b01100],
        Accent::Cedilla => [0, 0],
    }
}

fn rows_to_mask(rows: [&str; 7]) -> [u8; 7] {
    let mut mask = [0u8; 7];
    for (i, row) in rows.iter().enumerate() {
        for (j, bit) in row.chars().enumerate() {
            if bit == '1' {
                mask[i] |= 1 << (4 - j);
            }
        }
    }
    mask
}

/// Masker piksel glyph 5x7, termasuk huruf kecil dan aksen.
/// Huruf kecil: badan x-height di baris 2-6, aksen di baris 0-1.
/// Kapital beraksen: huruf disampel ke baris 2-6, aksen di atas.
/// Cedilla digambar sebagai ekor di baris terbawah.
pub(crate) fn glyph_mask(c: char) -> [u8; 7] {
    let Some((base, accent)) = decompose(c) else {
        return rows_to_mask(glyph(c));
    };
    let base_mask = rows_to_mask(glyph(base));
    if accent == Accent::Cedilla {
        if base.is_ascii_lowercase() {
            // Badan c naik satu baris, ekor cedilla di baris 6.
            return [
                0,
                base_mask[2],
                base_mask[3],
                base_mask[4],
                base_mask[5],
                base_mask[6],
                0b01100,
            ];
        }
        // Kapital C disampel ke baris 0-4, cedilla baris 5-6.
        return [
            base_mask[0],
            base_mask[1],
            base_mask[3],
            base_mask[5],
            base_mask[6],
            0b00100,
            0b01100,
        ];
    }
    let marks = accent_rows(accent);
    if base.is_ascii_lowercase() {
        // Badan huruf kecil sudah di baris 2-6 (titik i/j diganti aksen).
        [
            marks[0],
            marks[1],
            base_mask[2],
            base_mask[3],
            base_mask[4],
            base_mask[5],
            base_mask[6],
        ]
    } else {
        // Kapital disampel 7 -> 5 baris supaya aksen muat di atas.
        [
            marks[0],
            marks[1],
            base_mask[0],
            base_mask[1],
            base_mask[3],
            base_mask[5],
            base_mask[6],
        ]
    }
}

/// Ukuran teks satu atau banyak baris pada skala bulat.
/// Lebar per karakter 6*scale, tinggi per baris 8*scale.
pub fn text_size(text: &str, scale: u32) -> (u32, u32) {
    let scale = scale.max(1);
    let mut lines = 0u32;
    let mut max_chars = 0u32;
    for line in text.split('\n') {
        lines += 1;
        max_chars = max_chars.max(line.chars().count() as u32);
    }
    let w = if max_chars == 0 {
        0
    } else {
        max_chars * 6 * scale - scale
    };
    let h = if lines == 0 {
        0
    } else {
        lines * 8 * scale - scale
    };
    (w, h)
}

/// Campur satu piksel warna di atas piksel tujuan.
/// opacity 0..1 di luar alpha warna itu sendiri.
pub fn blend_pixel(img: &mut Rgba8, x: i32, y: i32, color: [u8; 4], opacity: f32) {
    let (w, h) = img.dimensions();
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let a = (color[3] as f32 / 255.0) * opacity.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let p = img.get_pixel_mut(x as u32, y as u32);
    for i in 0..3 {
        p[i] = (p[i] as f32 * (1.0 - a) + color[i] as f32 * a)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    p[3] = ((a + (p[3] as f32 / 255.0) * (1.0 - a)) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
}

/// Gambar teks bitmap. x,y adalah pojok kiri atas.
pub fn draw_text(
    img: &mut Rgba8,
    x: i32,
    y: i32,
    scale: u32,
    color: [u8; 4],
    opacity: f32,
    text: &str,
) {
    let scale = scale.max(1) as i32;
    for (line_idx, line) in text.split('\n').enumerate() {
        let base_y = y + line_idx as i32 * 8 * scale;
        for (char_idx, c) in line.chars().enumerate() {
            let base_x = x + char_idx as i32 * 6 * scale;
            let rows = glyph_mask(c);
            for (ry, row) in rows.iter().enumerate() {
                for rx in 0..5usize {
                    if row & (1 << (4 - rx)) == 0 {
                        continue;
                    }
                    for dy in 0..scale {
                        for dx in 0..scale {
                            blend_pixel(
                                img,
                                base_x + rx as i32 * scale + dx,
                                base_y + ry as i32 * scale + dy,
                                color,
                                opacity,
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Potong teks agar muat pada lebar piksel tertentu.
pub fn truncate_to_width(text: &str, scale: u32, max_width: u32) -> String {
    if max_width == 0 {
        return String::new();
    }
    let mut out = String::new();
    for c in text.chars() {
        let candidate = format!("{out}{c}");
        if text_size(&candidate, scale).0 > max_width {
            break;
        }
        out = candidate;
    }
    out
}


/// Stiker orisinal Rovira 0.6: bentuk geometri buatan sendiri,
/// bukan aset PhotoScape. Semua digambar prosedural dari poligon.
pub const STICKER_KINDS: &[&str] = &[
    "star", "heart", "arrow", "bubble", "burst", "check", "flower", "mountain",
];
/// Frame orisinal 0.6.
pub const FRAME_KINDS: &[&str] = &[
    "simple", "double", "dashed", "scallop", "film", "polaroid", "rounded",
];

fn point_in_polygon(px: f32, py: f32, points: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let (xi, yi) = (points[i][0], points[i][1]);
        let (xj, yj) = (points[j][0], points[j][1]);
        if (yi > py) != (yj > py) {
            let xint = xi + (py - yi) * (xj - xi) / (yj - yi);
            if px < xint {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// Isi poligon (koordinat gambar) dengan warna dan opacity.
pub fn fill_polygon(img: &mut Rgba8, points: &[[f32; 2]], color: [u8; 4], opacity: f32) {
    if points.len() < 3 {
        return;
    }
    let (iw, ih) = img.dimensions();
    let min_x = points.iter().map(|p| p[0]).fold(f32::MAX, f32::min).floor() as i32;
    let max_x = points.iter().map(|p| p[0]).fold(f32::MIN, f32::max).ceil() as i32;
    let min_y = points.iter().map(|p| p[1]).fold(f32::MAX, f32::min).floor() as i32;
    let max_y = points.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil() as i32;
    for py in min_y.max(0)..=max_y.min(ih as i32 - 1) {
        for px in min_x.max(0)..=max_x.min(iw as i32 - 1) {
            if point_in_polygon(px as f32 + 0.5, py as f32 + 0.5, points) {
                blend_pixel(img, px, py, color, opacity);
            }
        }
    }
}

fn fill_circle(img: &mut Rgba8, cx: f32, cy: f32, r: f32, color: [u8; 4], opacity: f32) {
    let ri = r.ceil() as i32;
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            if (dx * dx + dy * dy) as f32 <= r * r {
                blend_pixel(img, cx.round() as i32 + dx, cy.round() as i32 + dy, color, opacity);
            }
        }
    }
}

fn thick_line(img: &mut Rgba8, a: [f32; 2], b: [f32; 2], width: f32, color: [u8; 4], opacity: f32) {
    let dist = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let steps = (dist.ceil() as usize).max(1);
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        fill_circle(
            img,
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            width / 2.0,
            color,
            opacity,
        );
    }
}

/// Gambar stiker orisinal. x,y adalah titik tengah, size diameter
/// target piksel, rotation derajat searah jarum jam.
#[allow(clippy::too_many_arguments)]
pub fn draw_sticker(
    img: &mut Rgba8,
    kind: &str,
    x: i32,
    y: i32,
    size: u32,
    color: [u8; 4],
    opacity: f32,
    rotation: f32,
) -> Result<(), String> {
    if !STICKER_KINDS.contains(&kind) {
        return Err(format!("stiker {kind} tidak dikenal"));
    }
    let size = size.clamp(8, 4000) as f32;
    let r = size / 2.0;
    let (cx, cy) = (x as f32, y as f32);
    let rad = rotation.clamp(-360.0, 360.0).to_radians();
    let (sin, cos) = rad.sin_cos();
    let rot = |pts: Vec<[f32; 2]>| -> Vec<[f32; 2]> {
        pts.into_iter()
            .map(|p| {
                let (dx, dy) = (p[0] - cx, p[1] - cy);
                [cx + dx * cos - dy * sin, cy + dx * sin + dy * cos]
            })
            .collect()
    };
    let opacity = opacity.clamp(0.0, 1.0);
    match kind {
        "star" | "burst" => {
            let spikes = if kind == "star" { 5 } else { 12 };
            let inner = if kind == "star" { 0.45 } else { 0.72 };
            let mut pts = Vec::new();
            for i in 0..spikes * 2 {
                let angle = -std::f32::consts::FRAC_PI_2
                    + i as f32 * std::f32::consts::PI / spikes as f32;
                let rr = if i % 2 == 0 { r } else { r * inner };
                pts.push([cx + rr * angle.cos(), cy + rr * angle.sin()]);
            }
            fill_polygon(img, &rot(pts), color, opacity);
        }
        "heart" => {
            let mut pts = Vec::new();
            for i in 0..64 {
                let t = i as f32 / 64.0 * std::f32::consts::TAU;
                let hx = 16.0 * t.sin().powi(3);
                let hy = 13.0 * t.cos() - 5.0 * (2.0 * t).cos()
                    - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                pts.push([cx + hx / 17.0 * r, cy - hy / 17.0 * r]);
            }
            fill_polygon(img, &rot(pts), color, opacity);
        }
        "arrow" => {
            let pts = vec![
                [cx - r, cy - r * 0.28],
                [cx + r * 0.25, cy - r * 0.28],
                [cx + r * 0.25, cy - r * 0.72],
                [cx + r, cy],
                [cx + r * 0.25, cy + r * 0.72],
                [cx + r * 0.25, cy + r * 0.28],
                [cx - r, cy + r * 0.28],
            ];
            fill_polygon(img, &rot(pts), color, opacity);
        }
        "bubble" => {
            // Balon kata: kotak membulat (lingkaran sudut) + ekor.
            let (hw, hh) = (r, r * 0.68);
            let corner = r * 0.34;
            for py in (cy - hh) as i32..=(cy + hh) as i32 {
                for px in (cx - hw) as i32..=(cx + hw) as i32 {
                    let qx = (px as f32 - cx).abs() - (hw - corner);
                    let qy = (py as f32 - cy).abs() - (hh - corner);
                    let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt()
                        + qx.max(qy).min(0.0);
                    if d <= corner {
                        let p = rot(vec![[px as f32, py as f32]])[0];
                        blend_pixel(img, p[0].round() as i32, p[1].round() as i32, color, opacity);
                    }
                }
            }
            let tail = vec![
                [cx - r * 0.35, cy + hh * 0.8],
                [cx - r * 0.75, cy + r * 1.15],
                [cx + r * 0.05, cy + hh * 0.85],
            ];
            fill_polygon(img, &rot(tail), color, opacity);
        }
        "check" => {
            let pts = rot(vec![
                [cx - r * 0.85, cy + r * 0.05],
                [cx - r * 0.25, cy + r * 0.7],
                [cx + r * 0.9, cy - r * 0.75],
            ]);
            thick_line(img, pts[0], pts[1], size * 0.22, color, opacity);
            thick_line(img, pts[1], pts[2], size * 0.22, color, opacity);
        }
        "flower" => {
            for i in 0..6 {
                let angle = i as f32 * std::f32::consts::TAU / 6.0;
                let petal = rot(vec![[
                    cx + r * 0.55 * angle.cos(),
                    cy + r * 0.55 * angle.sin(),
                ]])[0];
                fill_circle(img, petal[0], petal[1], r * 0.42, color, opacity);
            }
            // Tengah bunga memakai warna yang digelapkan.
            let center = [
                (color[0] as f32 * 0.55) as u8,
                (color[1] as f32 * 0.55) as u8,
                (color[2] as f32 * 0.55) as u8,
                color[3],
            ];
            fill_circle(img, cx, cy, r * 0.3, center, opacity);
        }
        "mountain" => {
            let pts = vec![
                [cx - r, cy + r * 0.75],
                [cx - r * 0.25, cy - r * 0.55],
                [cx + r * 0.12, cy + r * 0.05],
                [cx + r * 0.42, cy - r * 0.35],
                [cx + r, cy + r * 0.75],
            ];
            fill_polygon(img, &rot(pts), color, opacity);
            let sun = rot(vec![[cx + r * 0.62, cy - r * 0.62]])[0];
            fill_circle(img, sun[0], sun[1], r * 0.2, color, opacity);
        }
        _ => unreachable!(),
    }
    Ok(())
}

/// Frame di atas gambar (kanvas tidak membesar, kecuali polaroid
/// yang ditangani resep dengan memperluas kanvas dulu).
pub fn draw_frame(
    img: &mut Rgba8,
    kind: &str,
    color: [u8; 4],
    size: u32,
    opacity: f32,
) -> Result<(), String> {
    if !FRAME_KINDS.contains(&kind) {
        return Err(format!("frame {kind} tidak dikenal"));
    }
    let (w, h) = img.dimensions();
    let size = size.clamp(2, 1000) as i32;
    let opacity = opacity.clamp(0.0, 1.0);
    let edge = |img: &mut Rgba8, inset: i32, thick: i32, dashed: bool| {
        let dash = (thick * 3).max(8);
        for py in inset..h as i32 - inset {
            for px in inset..w as i32 - inset {
                let on_edge = px - inset < thick
                    || w as i32 - inset - 1 - px < thick
                    || py - inset < thick
                    || h as i32 - inset - 1 - py < thick;
                if !on_edge {
                    continue;
                }
                if dashed {
                    let along = if py - inset < thick || h as i32 - inset - 1 - py < thick {
                        px
                    } else {
                        py
                    };
                    if (along / dash) % 2 == 1 {
                        continue;
                    }
                }
                blend_pixel(img, px, py, color, opacity);
            }
        }
    };
    match kind {
        "simple" | "polaroid" => edge(img, 0, size, false),
        "double" => {
            edge(img, 0, (size / 2).max(1), false);
            edge(img, size, (size / 3).max(1), false);
        }
        "dashed" => edge(img, 0, size, true),
        "scallop" => {
            let r = (size as f32).max(4.0);
            let step = (r * 1.4).max(6.0);
            let mut x = 0.0;
            while x <= w as f32 {
                fill_circle(img, x, 0.0, r, color, opacity);
                fill_circle(img, x, h as f32 - 1.0, r, color, opacity);
                x += step;
            }
            let mut y = 0.0;
            while y <= h as f32 {
                fill_circle(img, 0.0, y, r, color, opacity);
                fill_circle(img, w as f32 - 1.0, y, r, color, opacity);
                y += step;
            }
        }
        "film" => {
            // Pita film: bar hitam atas/bawah + lubang terang.
            let bar = size * 2;
            let black = [12, 12, 12, 255];
            for py in 0..h as i32 {
                if py < bar || py >= h as i32 - bar {
                    for px in 0..w as i32 {
                        blend_pixel(img, px, py, black, opacity);
                    }
                }
            }
            let hole_w = (size).max(4);
            let hole_h = (size / 2).max(3);
            let step = hole_w * 2;
            let mut x = hole_w / 2;
            while x + hole_w < w as i32 {
                for (top, _) in [(bar / 2 - hole_h / 2, 0), (h as i32 - bar / 2 - hole_h / 2, 0)] {
                    for py in top..top + hole_h {
                        for px in x..x + hole_w {
                            blend_pixel(img, px, py, [240, 240, 240, 255], opacity);
                        }
                    }
                }
                x += step;
            }
        }
        "rounded" => {
            // Sudut membulat: di luar radius jadi transparan, lalu
            // garis tepi mengikuti lengkung sederhana.
            let r = (size * 3).clamp(8, 600) as f32;
            for py in 0..h as i32 {
                for px in 0..w as i32 {
                    let qx = (px as f32).min(w as f32 - 1.0 - px as f32);
                    let qy = (py as f32).min(h as f32 - 1.0 - py as f32);
                    if qx < r && qy < r {
                        let d = ((r - qx).powi(2) + (r - qy).powi(2)).sqrt();
                        if d > r {
                            img.get_pixel_mut(px as u32, py as u32)[3] = 0;
                        } else if d > r - size as f32 {
                            blend_pixel(img, px, py, color, opacity);
                        }
                    } else if qx < size as f32 || qy < size as f32 {
                        blend_pixel(img, px, py, color, opacity);
                    }
                }
            }
        }
        _ => unreachable!(),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teks_mengubah_piksel_dan_ukuran_benar() {
        let mut img = ImageBuffer::from_pixel(60, 20, Rgba([0, 0, 0, 255]));
        draw_text(&mut img, 2, 2, 2, [255, 255, 255, 255], 1.0, "A1");
        assert!(img.pixels().any(|p| p[0] > 200));
        assert_eq!(text_size("A1", 2), (22, 14));
        assert_eq!(text_size("", 2).0, 0);
        assert_eq!(truncate_to_width("abcdef", 1, 17), "abc");
    }

    #[test]
    fn huruf_kecil_beda_dari_kapital() {
        for (lower, upper) in ('a'..='z').zip('A'..='Z') {
            assert_ne!(
                glyph_mask(lower),
                glyph_mask(upper),
                "huruf {lower} sama dengan {upper}"
            );
            assert_ne!(glyph_mask(lower), glyph_mask('~'), "huruf {lower} jadi kotak");
        }
        // Gambar nyata: "a" dan "A" menghasilkan piksel berbeda.
        let mut a = ImageBuffer::from_pixel(20, 10, Rgba([0, 0, 0, 255]));
        let mut big_a = a.clone();
        draw_text(&mut a, 1, 1, 1, [255, 255, 255, 255], 1.0, "a");
        draw_text(&mut big_a, 1, 1, 1, [255, 255, 255, 255], 1.0, "A");
        assert_ne!(a.as_raw(), big_a.as_raw());
    }

    #[test]
    fn aksen_latin1_tidak_kotak() {
        let box_glyph = glyph_mask('~');
        let accented = "àáâäèéêëìíîïòóôöùúûüñçÿýÀÁÂÄÈÉÊËÌÍÎÏÒÓÔÖÙÚÛÜÑÇŸÝ";
        for c in accented.chars() {
            assert_ne!(glyph_mask(c), box_glyph, "{c} jadi kotak");
        }
        // Aksen berbeda menghasilkan glyph berbeda dari dasarnya
        // dan dari aksen lain pada huruf yang sama.
        for group in ["aàáâä", "eèéêë", "iìíîï", "oòóôö", "uùúûü", "AÀÁÂÄ", "EÈÉÊË"] {
            let masks: Vec<[u8; 7]> = group.chars().map(glyph_mask).collect();
            for i in 0..masks.len() {
                for j in i + 1..masks.len() {
                    assert_ne!(masks[i], masks[j], "grup {group} indeks {i} sama {j}");
                }
            }
        }
        assert_ne!(glyph_mask('ç'), glyph_mask('c'));
        assert_ne!(glyph_mask('Ç'), glyph_mask('C'));
        assert_ne!(glyph_mask('ñ'), glyph_mask('n'));
        assert_ne!(glyph_mask('Ñ'), glyph_mask('N'));
        assert_ne!(glyph_mask('ÿ'), glyph_mask('y'));
        assert_ne!(glyph_mask('ý'), glyph_mask('ÿ'));
        // Gambar teks beraksen mengubah piksel.
        let mut img = ImageBuffer::from_pixel(80, 12, Rgba([0, 0, 0, 255]));
        draw_text(&mut img, 1, 1, 1, [255, 255, 255, 255], 1.0, "Café ñoño");
        assert!(img.pixels().filter(|p| p[0] > 200).count() > 40);
    }
    #[test]
    fn stiker_dan_frame_orisinal_mengubah_piksel() {
        for kind in STICKER_KINDS {
            let mut img = ImageBuffer::from_pixel(120, 120, Rgba([0, 0, 0, 255]));
            draw_sticker(&mut img, kind, 60, 60, 80, [255, 200, 0, 255], 1.0, 15.0).unwrap();
            assert!(
                img.pixels().filter(|p| p[0] > 120).count() > 100,
                "stiker {kind} tidak tergambar"
            );
        }
        assert!(draw_sticker(
            &mut ImageBuffer::from_pixel(10, 10, Rgba([0, 0, 0, 255])),
            "tidak-ada", 5, 5, 20, [255, 255, 255, 255], 1.0, 0.0
        )
        .is_err());
        for kind in FRAME_KINDS {
            let mut img = ImageBuffer::from_pixel(140, 100, Rgba([30, 30, 30, 255]));
            draw_frame(&mut img, kind, [255, 255, 255, 255], 8, 1.0).unwrap();
            assert_ne!(img.get_pixel(70, 2).0, [30, 30, 30, 255], "frame {kind}");
        }
        // Rounded: sudut jadi transparan.
        let mut img = ImageBuffer::from_pixel(140, 100, Rgba([30, 30, 30, 255]));
        draw_frame(&mut img, "rounded", [255, 255, 255, 255], 8, 1.0).unwrap();
        assert_eq!(img.get_pixel(0, 0)[3], 0);
        assert_eq!(img.get_pixel(70, 50)[3], 255);
    }
}
