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
}
