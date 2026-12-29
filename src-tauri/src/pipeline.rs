//! Pipeline gambar Rust: decode terbatas, orientasi EXIF, proxy,
//! tile, encode, hash. UI tidak pernah memegang piksel penuh.
//!
//! Orientasi EXIF 1-8 diterapkan saat decode di semua jalur
//! (buka, batch, gabung, belah, thumbnail, pipet), jadi piksel
//! yang beredar selalu tegak. Ekspor ditulis dari piksel tanpa
//! EXIF/GPS; hanya profil ICC yang boleh ikut, dan hanya ke
//! format yang sama (JPEG APP2, PNG iCCP).

use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader, Limits};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read};
use std::path::Path;

pub const MAX_SIDE: u32 = 32_768;
pub const MAX_PIXELS: u64 = 200_000_000;
pub const PROXY_LONG_SIDE: u32 = 2_048;
pub const TILE_SIZE: u32 = 512;
/// Batas alokasi decoder. Gambar 100 MP RGBA butuh 400 MB;
/// 1,5 GB memberi ruang kerja tanpa membiarkan gambar bom.
const MAX_ALLOC: u64 = 1_500_000_000;

pub fn check_limits(w: u32, h: u32) -> Result<(), String> {
    if w == 0 || h == 0 {
        return Err("dimensi gambar nol".to_string());
    }
    if w > MAX_SIDE || h > MAX_SIDE {
        return Err(format!(
            "sisi gambar {w}x{h} melewati batas {MAX_SIDE} piksel"
        ));
    }
    if (w as u64) * (h as u64) > MAX_PIXELS {
        return Err(format!(
            "gambar {w}x{h} melewati batas {} megapiksel",
            MAX_PIXELS / 1_000_000
        ));
    }
    Ok(())
}

fn decoder_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC);
    limits
}

pub struct Decoded {
    /// Piksel sesudah orientasi EXIF diterapkan (tegak).
    pub image: DynamicImage,
    pub format: String,
    /// Orientasi EXIF sumber 1-8, 1 bila tidak ada/tidak valid.
    pub orientation: u16,
    /// Profil ICC sumber (JPEG APP2 / PNG iCCP), bila ada dan
    /// lolos validasi dasar. Hanya untuk ekspor format sama.
    pub icc_profile: Option<Vec<u8>>,
    /// Jumlah frame GIF (dihitung dari struktur blok, tanpa
    /// decode semua frame). None untuk format lain.
    pub frame_count: Option<u32>,
}

/// Decode dari path. Format ditebak dari isi berkas, bukan ekstensi.
/// Berkas rusak menjadi Err per item, bukan panic. Byte dibaca
/// sekali supaya orientasi, ICC, dan frame GIF ikut terbaca.
pub fn decode_path(path: &Path) -> Result<Decoded, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("tidak bisa membuka berkas: {e}"))?;
    decode_bytes(&bytes)
}

pub fn decode_bytes(bytes: &[u8]) -> Result<Decoded, String> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("tidak bisa membaca data gambar: {e}"))?;
    let format = reader
        .format()
        .ok_or_else(|| "format gambar tidak dikenal".to_string())?;
    check_supported(format)?;
    reader.limits(decoder_limits());
    let image = reader
        .decode()
        .map_err(|e| format!("gagal decode gambar: {e}"))?;
    let (w, h) = image.dimensions();
    check_limits(w, h)?;
    let orientation = exif_orientation(bytes);
    let image = apply_orientation(image, orientation);
    let icc_profile = extract_icc(bytes, format);
    let frame_count = if format == ImageFormat::Gif {
        gif_frame_count(bytes)
    } else {
        None
    };
    Ok(Decoded {
        image,
        format: format_name(format).to_string(),
        orientation,
        icc_profile,
        frame_count,
    })
}

/// Nilai tag Orientation EXIF (1-8). Di luar itu dianggap 1.
/// JPEG, PNG eXIf, dan TIFF dibaca kamadak-exif.
pub fn exif_orientation(bytes: &[u8]) -> u16 {
    let reader = exif::Reader::new();
    let parsed = match reader.read_from_container(&mut Cursor::new(bytes)) {
        Ok(p) => p,
        Err(_) => return 1,
    };
    let field = parsed
        .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
        .or_else(|| parsed.fields().find(|f| f.tag == exif::Tag::Orientation));
    match field.map(|f| &f.value) {
        Some(exif::Value::Short(values)) => match values.first() {
            Some(v @ 1..=8) => *v,
            _ => 1,
        },
        _ => 1,
    }
}

/// Terapkan orientasi EXIF ke piksel. Pemetaan koordinat tersimpan
/// (x,y) pada gambar W x H ke koordinat visual:
/// 1 (x,y), 2 (W-1-x,y), 3 (W-1-x,H-1-y), 4 (x,H-1-y),
/// 5 (y,x), 6 (H-1-y,x), 7 (H-1-y,W-1-x), 8 (y,W-1-x).
pub fn apply_orientation(img: DynamicImage, orientation: u16) -> DynamicImage {
    match orientation {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate90().flipv(),
        8 => img.rotate270(),
        _ => img,
    }
}

/// True bila orientasi menukar lebar dan tinggi (5-8).
pub fn orientation_swaps_axes(orientation: u16) -> bool {
    (5..=8).contains(&orientation)
}

/// Hitung frame GIF dari struktur blok tanpa decode piksel:
/// lewati header, tabel warna, ekstensi, dan sub-blok data.
pub fn gif_frame_count(bytes: &[u8]) -> Option<u32> {
    if bytes.len() < 13 || !matches!(&bytes[0..6], b"GIF87a" | b"GIF89a") {
        return None;
    }
    let packed = bytes[10];
    let mut pos = 13usize;
    if packed & 0x80 != 0 {
        let gct = 3usize << ((packed & 0x07) + 1);
        pos = pos.checked_add(gct)?;
    }
    let skip_sub_blocks = |bytes: &[u8], mut pos: usize| -> Option<usize> {
        loop {
            let size = *bytes.get(pos)? as usize;
            pos += 1;
            if size == 0 {
                return Some(pos);
            }
            pos = pos.checked_add(size)?;
            if pos > bytes.len() {
                return None;
            }
        }
    };
    let mut frames = 0u32;
    loop {
        match *bytes.get(pos)? {
            0x3B => break, // trailer
            0x21 => {
                // Ekstensi: label 1 byte lalu sub-blok.
                pos = skip_sub_blocks(bytes, pos + 2)?;
            }
            0x2C => {
                // Image descriptor 9 byte sesudah pemisah.
                let desc = bytes.get(pos + 1..pos + 10)?;
                let local_packed = desc[8];
                pos += 10;
                if local_packed & 0x80 != 0 {
                    let lct = 3usize << ((local_packed & 0x07) + 1);
                    pos = pos.checked_add(lct)?;
                }
                pos += 1; // ukuran kode LZW minimum
                pos = skip_sub_blocks(bytes, pos)?;
                frames += 1;
            }
            _ => return None,
        }
    }
    Some(frames)
}

fn check_supported(format: ImageFormat) -> Result<(), String> {
    match format {
        ImageFormat::Jpeg
        | ImageFormat::Png
        | ImageFormat::WebP
        | ImageFormat::Bmp
        | ImageFormat::Tiff
        | ImageFormat::Gif => Ok(()),
        other => Err(format!(
            "format {} belum didukung spike",
            format_name(other)
        )),
    }
}

pub fn format_name(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "jpeg",
        ImageFormat::Png => "png",
        ImageFormat::WebP => "webp",
        ImageFormat::Bmp => "bmp",
        ImageFormat::Tiff => "tiff",
        ImageFormat::Gif => "gif",
        _ => "lainnya",
    }
}

pub fn parse_format(name: &str) -> Result<ImageFormat, String> {
    match name.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => Ok(ImageFormat::Jpeg),
        "png" => Ok(ImageFormat::Png),
        "webp" => Ok(ImageFormat::WebP),
        "bmp" => Ok(ImageFormat::Bmp),
        "tif" | "tiff" => Ok(ImageFormat::Tiff),
        "gif" => Ok(ImageFormat::Gif),
        _ => Err(format!("format ekspor {name} tidak dikenal")),
    }
}

pub fn extension_for(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Png => "png",
        ImageFormat::WebP => "webp",
        ImageFormat::Bmp => "bmp",
        ImageFormat::Tiff => "tiff",
        ImageFormat::Gif => "gif",
        _ => "bin",
    }
}

/// Encode dari piksel saja. Tidak ada jalur metadata di sini,
/// jadi ekspor bawaan tidak membawa EXIF, GPS, XMP, atau IPTC.
pub fn encode_image(img: &DynamicImage, format_name: &str, quality: u8) -> Result<Vec<u8>, String> {
    let format = parse_format(format_name)?;
    let mut buf: Vec<u8> = Vec::new();
    match format {
        ImageFormat::Jpeg => {
            // JPEG tidak punya alpha: ratakan ke putih secara eksplisit.
            let rgb = flatten_to_white(img);
            let mut enc =
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality.clamp(1, 100));
            enc.encode_image(&rgb.to_rgb8())
                .map_err(|e| format!("gagal encode JPEG: {e}"))?;
        }
        _ => {
            img.write_to(&mut Cursor::new(&mut buf), format)
                .map_err(|e| format!("gagal encode {}: {e}", format_name))?;
        }
    }
    Ok(buf)
}

/// Catatan jujur untuk format ekspor. WebP dari pustaka image
/// selalu lossless; pilihan kualitas tidak berpengaruh.
pub fn format_note(format_name: &str) -> Option<&'static str> {
    if format_name.eq_ignore_ascii_case("webp") {
        Some("WebP disimpan lossless; pilihan kualitas tidak berpengaruh pada format ini.")
    } else {
        None
    }
}

const ICC_MAX_BYTES: usize = 16 * 1024 * 1024;

/// Validasi dasar profil ICC sebelum disalin: ukuran pada header
/// cocok, tanda tangan 'acsp' di offset 36, tidak raksasa.
fn icc_is_plausible(profile: &[u8]) -> bool {
    if profile.len() < 128 || profile.len() > ICC_MAX_BYTES {
        return false;
    }
    let declared = u32::from_be_bytes([profile[0], profile[1], profile[2], profile[3]]) as usize;
    declared == profile.len() && &profile[36..40] == b"acsp"
}

/// Ambil profil ICC dari JPEG (segmen APP2 "ICC_PROFILE") atau
/// PNG (chunk iCCP). Format lain: None.
pub fn extract_icc(bytes: &[u8], format: ImageFormat) -> Option<Vec<u8>> {
    let profile = match format {
        ImageFormat::Jpeg => extract_icc_jpeg(bytes)?,
        ImageFormat::Png => extract_icc_png(bytes)?,
        _ => return None,
    };
    if icc_is_plausible(&profile) {
        Some(profile)
    } else {
        None
    }
}

fn extract_icc_jpeg(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut parts: Vec<(u8, Vec<u8>)> = Vec::new();
    let mut total: Option<u8> = None;
    let mut pos = 2usize;
    while pos + 4 <= bytes.len() {
        if bytes[pos] != 0xFF {
            return None;
        }
        let marker = bytes[pos + 1];
        if marker == 0xDA || marker == 0xD9 {
            break; // SOS/EOI: metadata selesai
        }
        if (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            pos += 2;
            continue;
        }
        let len = u16::from_be_bytes([bytes[pos + 2], bytes[pos + 3]]) as usize;
        if len < 2 || pos + 2 + len > bytes.len() {
            return None;
        }
        let segment = &bytes[pos + 4..pos + 2 + len];
        if marker == 0xE2 && segment.len() > 14 && &segment[0..12] == b"ICC_PROFILE\0" {
            let (seq, count) = (segment[12], segment[13]);
            if seq == 0 || count == 0 || seq > count {
                return None;
            }
            total = Some(count);
            parts.push((seq, segment[14..].to_vec()));
        }
        pos += 2 + len;
    }
    let total = total? as usize;
    if parts.len() != total {
        return None;
    }
    parts.sort_by_key(|(seq, _)| *seq);
    let mut profile = Vec::new();
    for (i, (seq, data)) in parts.into_iter().enumerate() {
        if seq as usize != i + 1 {
            return None;
        }
        profile.extend_from_slice(&data);
        if profile.len() > ICC_MAX_BYTES {
            return None;
        }
    }
    Some(profile)
}

fn extract_icc_png(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 8 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let mut pos = 8usize;
    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
            as usize;
        let kind = &bytes[pos + 4..pos + 8];
        let data_start = pos + 8;
        let data_end = data_start.checked_add(len)?;
        if data_end + 4 > bytes.len() {
            return None;
        }
        if kind == b"iCCP" {
            let data = &bytes[data_start..data_end];
            let nul = data.iter().position(|b| *b == 0)?;
            // Sesudah nama profil: 1 byte metode kompresi (0=zlib).
            if data.get(nul + 1) != Some(&0) {
                return None;
            }
            let compressed = &data[nul + 2..];
            let mut decoder = flate2::read::ZlibDecoder::new(compressed);
            let mut profile = Vec::new();
            decoder
                .by_ref()
                .take((ICC_MAX_BYTES + 1) as u64)
                .read_to_end(&mut profile)
                .ok()?;
            if profile.len() > ICC_MAX_BYTES {
                return None;
            }
            return Some(profile);
        }
        if kind == b"IDAT" || kind == b"IEND" {
            break;
        }
        pos = data_end + 4;
    }
    None
}

/// Encode lalu salin profil ICC bila format tujuan JPEG/PNG dan
/// profil valid. Mengembalikan byte dan apakah ICC ikut tersalin.
/// Pemanggil wajib hanya meneruskan ICC dari sumber format sama.
pub fn encode_with_icc(
    img: &DynamicImage,
    format_name: &str,
    quality: u8,
    icc_profile: Option<&[u8]>,
) -> Result<(Vec<u8>, bool), String> {
    let bytes = encode_image(img, format_name, quality)?;
    let Some(profile) = icc_profile.filter(|p| icc_is_plausible(p)) else {
        return Ok((bytes, false));
    };
    let format = parse_format(format_name)?;
    let injected = match format {
        ImageFormat::Jpeg => inject_icc_jpeg(&bytes, profile),
        ImageFormat::Png => inject_icc_png(&bytes, profile),
        _ => None,
    };
    match injected {
        Some(out) => Ok((out, true)),
        None => Ok((bytes, false)),
    }
}

fn inject_icc_jpeg(bytes: &[u8], profile: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 2 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    // Sisipkan sesudah APP0 JFIF bila ada, selain itu sesudah SOI.
    let mut insert_at = 2usize;
    if bytes.len() >= 6 && bytes[2] == 0xFF && bytes[3] == 0xE0 {
        let len = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
        if len >= 2 && 4 + len <= bytes.len() {
            insert_at = 4 + len;
        }
    }
    // Data segmen maks 65533; header ICC_PROFILE 14 byte.
    let chunk_max = 65533 - 14;
    let chunks: Vec<&[u8]> = profile.chunks(chunk_max).collect();
    if chunks.is_empty() || chunks.len() > 255 {
        return None;
    }
    let total = chunks.len() as u8;
    let mut out = Vec::with_capacity(bytes.len() + profile.len() + chunks.len() * 18);
    out.extend_from_slice(&bytes[..insert_at]);
    for (i, chunk) in chunks.iter().enumerate() {
        let seg_len = (2 + 14 + chunk.len()) as u16;
        out.extend_from_slice(&[0xFF, 0xE2]);
        out.extend_from_slice(&seg_len.to_be_bytes());
        out.extend_from_slice(b"ICC_PROFILE\0");
        out.push((i + 1) as u8);
        out.push(total);
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&bytes[insert_at..]);
    Some(out)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn inject_icc_png(bytes: &[u8], profile: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 8 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    // Lewati chunk IHDR (wajib pertama): 8 tanda tangan +
    // 4 panjang + 4 jenis + 13 data + 4 CRC = 33.
    if bytes.len() < 33 || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let insert_at = 33usize;
    let mut compressed = Vec::new();
    {
        use std::io::Write;
        let mut encoder =
            flate2::write::ZlibEncoder::new(&mut compressed, flate2::Compression::default());
        encoder.write_all(profile).ok()?;
        encoder.finish().ok()?;
    }
    let mut chunk_data = Vec::with_capacity(compressed.len() + 16);
    chunk_data.extend_from_slice(b"ICC Profile\0");
    chunk_data.push(0); // kompresi zlib
    chunk_data.extend_from_slice(&compressed);
    let mut out = Vec::with_capacity(bytes.len() + chunk_data.len() + 12);
    out.extend_from_slice(&bytes[..insert_at]);
    out.extend_from_slice(&(chunk_data.len() as u32).to_be_bytes());
    let crc_start = out.len();
    out.extend_from_slice(b"iCCP");
    out.extend_from_slice(&chunk_data);
    let crc = crc32(&out[crc_start..]);
    out.extend_from_slice(&crc.to_be_bytes());
    out.extend_from_slice(&bytes[insert_at..]);
    Some(out)
}

fn flatten_to_white(img: &DynamicImage) -> DynamicImage {
    flatten_to_color(img, [255, 255, 255, 255])
}

/// Ratakan alpha ke warna latar pilihan. Hasil selalu RGB8.
pub fn flatten_to_color(img: &DynamicImage, bg: [u8; 4]) -> DynamicImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = image::ImageBuffer::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p[3] as f32 / 255.0;
        let mix = |c: u8, b: u8| (c as f32 * a + b as f32 * (1.0 - a)).round() as u8;
        out.put_pixel(
            x,
            y,
            image::Rgb([mix(p[0], bg[0]), mix(p[1], bg[1]), mix(p[2], bg[2])]),
        );
    }
    DynamicImage::ImageRgb8(out)
}

/// Parse warna hex "#rgb", "#rrggbb", atau "#rrggbbaa".
/// Tanda pagar boleh tidak ada.
pub fn parse_hex_color(text: &str) -> Result<[u8; 4], String> {
    let hex = text.trim().trim_start_matches('#');
    let pair = |s: &str| -> Result<u8, String> {
        u8::from_str_radix(s, 16).map_err(|_| format!("warna hex {text} tidak valid"))
    };
    match hex.len() {
        3 => {
            let mut out = [0u8; 4];
            for (i, c) in hex.chars().enumerate() {
                let v = c
                    .to_digit(16)
                    .ok_or_else(|| format!("warna hex {text} tidak valid"))?
                    as u8;
                out[i] = v * 16 + v;
            }
            out[3] = 255;
            Ok(out)
        }
        6 => Ok([pair(&hex[0..2])?, pair(&hex[2..4])?, pair(&hex[4..6])?, 255]),
        8 => Ok([
            pair(&hex[0..2])?,
            pair(&hex[2..4])?,
            pair(&hex[4..6])?,
            pair(&hex[6..8])?,
        ]),
        _ => Err(format!("warna hex {text} tidak valid")),
    }
}

/// Dimensi sesudah orientasi EXIF (lebar/tinggi tertukar untuk
/// orientasi 5-8), dari header berkas tanpa decode piksel penuh.
/// Dipakai scan folder dan hitung tata letak gabung/kolase.
/// Orientasi dibaca dari byte berkas untuk JPEG/PNG/TIFF.
pub fn dimensions_path(path: &Path) -> Result<(u32, u32, String), String> {
    let mut reader = ImageReader::open(path)
        .map_err(|e| format!("tidak bisa membuka berkas: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("tidak bisa membaca berkas: {e}"))?;
    let format = reader
        .format()
        .ok_or_else(|| "format gambar tidak dikenal".to_string())?;
    check_supported(format)?;
    reader.limits(decoder_limits());
    let (w, h) = reader
        .into_dimensions()
        .map_err(|e| format!("gagal membaca dimensi gambar: {e}"))?;
    check_limits(w, h)?;
    let orientation = match format {
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::Tiff => std::fs::read(path)
            .map(|bytes| exif_orientation(&bytes))
            .unwrap_or(1),
        _ => 1,
    };
    let (w, h) = if orientation_swaps_axes(orientation) {
        (h, w)
    } else {
        (w, h)
    };
    Ok((w, h, format_name(format).to_string()))
}

/// Kecilkan sisi terpanjang ke batas, rasio tetap. Tidak pernah
/// memperbesar. Batas 0 berarti tanpa perubahan.
pub fn resize_max_side(img: &DynamicImage, max_side: u32) -> DynamicImage {
    if max_side == 0 {
        return img.clone();
    }
    let (w, h) = img.dimensions();
    let long = w.max(h);
    if long <= max_side {
        return img.clone();
    }
    let scale = max_side as f64 / long as f64;
    let nw = ((w as f64 * scale).round() as u32).max(1);
    let nh = ((h as f64 * scale).round() as u32).max(1);
    img.resize_exact(nw, nh, image::imageops::FilterType::Triangle)
}

/// Proxy sisi panjang maks 2048 sebagai data URL. JPEG bila tanpa
/// alpha supaya IPC ringan, PNG bila alpha harus terlihat.
/// Resize memakai image::imageops Triangle. fast_image_resize
/// dinilai ulang sesudah spike bila proxy terasa lambat.
pub fn proxy_data_url(img: &DynamicImage) -> Result<(String, u32, u32), String> {
    scaled_data_url(img, PROXY_LONG_SIDE)
}

/// Data URL dengan sisi terpanjang dibatasi max_side. JPEG bila
/// tanpa alpha supaya IPC ringan, PNG bila alpha harus terlihat.
pub fn scaled_data_url(img: &DynamicImage, max_side: u32) -> Result<(String, u32, u32), String> {
    let proxy = resize_max_side(img, max_side);
    let (pw, ph) = proxy.dimensions();
    let (bytes, mime) = if proxy.color().has_alpha() {
        (encode_image(&proxy, "png", 90)?, "image/png")
    } else {
        (encode_image(&proxy, "jpeg", 85)?, "image/jpeg")
    };
    Ok((
        format!("data:{mime};base64,{}", STANDARD.encode(&bytes)),
        pw,
        ph,
    ))
}

/// Tile 512x512 dari gambar hasil render, untuk zoom tinggi.
/// Spike mengambil tile per permintaan viewport dari render
/// ter-cache, bukan piramida tile penuh. Batas itu dicatat jujur
/// di README dan laporan spike.
pub fn tile_data_url(img: &DynamicImage, x: u32, y: u32) -> Result<(String, u32, u32), String> {
    let (w, h) = img.dimensions();
    if x >= w || y >= h {
        return Err("tile di luar gambar".to_string());
    }
    let tw = TILE_SIZE.min(w - x);
    let th = TILE_SIZE.min(h - y);
    let tile = img.crop_imm(x, y, tw, th);
    let bytes = encode_image(&tile, "png", 90)?;
    Ok((
        format!("data:image/png;base64,{}", STANDARD.encode(&bytes)),
        tw,
        th,
    ))
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn hash_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("tidak bisa membaca berkas: {e}"))?;
    Ok(sha256_hex(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batas_dimensi_ditolak() {
        assert!(check_limits(40_000, 10).is_err());
        assert!(check_limits(20_000, 20_000).is_err()); // 400 MP
        assert!(check_limits(6_000, 4_000).is_ok()); // 24 MP
        assert!(check_limits(0, 10).is_err());
    }

    #[test]
    fn warna_hex_diparse() {
        assert_eq!(parse_hex_color("#f5c518").unwrap(), [245, 197, 24, 255]);
        assert_eq!(parse_hex_color("fff").unwrap(), [255, 255, 255, 255]);
        assert_eq!(parse_hex_color("#00000080").unwrap(), [0, 0, 0, 128]);
        assert!(parse_hex_color("#zzzzzz").is_err());
        assert!(parse_hex_color("#12345").is_err());
    }

    #[test]
    fn berkas_rusak_gagal_tanpa_panic() {
        assert!(decode_bytes(&[0xff, 0xd8, 0x00, 0x01]).is_err());
        assert!(decode_bytes(b"bukan gambar sama sekali").is_err());
        assert!(decode_bytes(&[]).is_err());
    }

    /// Gambar 3x2 berlabel: nilai R = indeks baris-mayor 0..5.
    fn labeled() -> DynamicImage {
        let mut buf = image::ImageBuffer::new(3, 2);
        for y in 0..2u32 {
            for x in 0..3u32 {
                buf.put_pixel(x, y, image::Rgba([(y * 3 + x) as u8, 0, 0, 255]));
            }
        }
        DynamicImage::ImageRgba8(buf)
    }

    fn grid(img: &DynamicImage) -> Vec<Vec<u8>> {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        (0..h)
            .map(|y| (0..w).map(|x| rgba.get_pixel(x, y)[0]).collect())
            .collect()
    }

    #[test]
    fn orientasi_1_sampai_8_pemetaan_benar() {
        // Tersimpan: baris [0 1 2] / [3 4 5].
        let expected: [(u16, Vec<Vec<u8>>); 8] = [
            (1, vec![vec![0, 1, 2], vec![3, 4, 5]]),
            (2, vec![vec![2, 1, 0], vec![5, 4, 3]]),
            (3, vec![vec![5, 4, 3], vec![2, 1, 0]]),
            (4, vec![vec![3, 4, 5], vec![0, 1, 2]]),
            (5, vec![vec![0, 3], vec![1, 4], vec![2, 5]]),
            (6, vec![vec![3, 0], vec![4, 1], vec![5, 2]]),
            (7, vec![vec![5, 2], vec![4, 1], vec![3, 0]]),
            (8, vec![vec![2, 5], vec![1, 4], vec![0, 3]]),
        ];
        for (orientation, want) in expected {
            let out = apply_orientation(labeled(), orientation);
            assert_eq!(grid(&out), want, "orientasi {orientation}");
            assert_eq!(
                orientation_swaps_axes(orientation),
                orientation >= 5,
                "sumbu orientasi {orientation}"
            );
        }
        // Nilai tidak valid diperlakukan sebagai 1.
        assert_eq!(grid(&apply_orientation(labeled(), 0)), grid(&labeled()));
        assert_eq!(grid(&apply_orientation(labeled(), 9)), grid(&labeled()));
    }

    /// JPEG sintetis dengan segmen APP1 EXIF berisi Orientation.
    fn jpeg_with_orientation(orientation: u16) -> Vec<u8> {
        let base = encode_image(&labeled(), "jpeg", 95).unwrap();
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II*\0\x08\0\0\0"); // header, IFD0 di 8
        tiff.extend_from_slice(&1u16.to_le_bytes()); // 1 entri
        tiff.extend_from_slice(&0x0112u16.to_le_bytes()); // Orientation
        tiff.extend_from_slice(&3u16.to_le_bytes()); // SHORT
        tiff.extend_from_slice(&1u32.to_le_bytes()); // count
        tiff.extend_from_slice(&orientation.to_le_bytes());
        tiff.extend_from_slice(&[0, 0]);
        tiff.extend_from_slice(&0u32.to_le_bytes()); // IFD berikut: tidak ada
        let mut app1 = Vec::new();
        app1.extend_from_slice(b"Exif\0\0");
        app1.extend_from_slice(&tiff);
        let mut out = Vec::new();
        out.extend_from_slice(&base[0..2]); // SOI
        out.extend_from_slice(&[0xFF, 0xE1]);
        out.extend_from_slice(&((app1.len() + 2) as u16).to_be_bytes());
        out.extend_from_slice(&app1);
        out.extend_from_slice(&base[2..]);
        out
    }

    #[test]
    fn decode_menerapkan_orientasi_dan_ekspor_tegak_tanpa_exif() {
        for orientation in 1..=8u16 {
            let bytes = jpeg_with_orientation(orientation);
            assert_eq!(exif_orientation(&bytes), orientation);
            let decoded = decode_bytes(&bytes).unwrap();
            assert_eq!(decoded.orientation, orientation);
            let want_dims = if orientation >= 5 { (2, 3) } else { (3, 2) };
            assert_eq!(decoded.image.dimensions(), want_dims, "orientasi {orientation}");
            // Ekspor dari piksel: tegak, tanpa EXIF sama sekali.
            let exported = encode_image(&decoded.image, "jpeg", 95).unwrap();
            assert_eq!(exif_orientation(&exported), 1);
            assert!(
                !exported.windows(4).any(|w| w == b"Exif"),
                "ekspor orientasi {orientation} masih membawa EXIF"
            );
            let again = decode_bytes(&exported).unwrap();
            assert_eq!(again.image.dimensions(), want_dims);
        }
    }

    fn synthetic_icc(size: usize) -> Vec<u8> {
        let mut profile = vec![0u8; size];
        profile[0..4].copy_from_slice(&(size as u32).to_be_bytes());
        profile[36..40].copy_from_slice(b"acsp");
        for (i, b) in profile.iter_mut().enumerate().skip(128) {
            *b = (i % 251) as u8;
        }
        profile
    }

    #[test]
    fn icc_jpeg_dan_png_bolak_balik() {
        let img = labeled();
        for (format, fmt) in [("jpeg", ImageFormat::Jpeg), ("png", ImageFormat::Png)] {
            let profile = synthetic_icc(560);
            let (bytes, copied) = encode_with_icc(&img, format, 90, Some(&profile)).unwrap();
            assert!(copied, "ICC {format} harus tersalin");
            assert_eq!(extract_icc(&bytes, fmt).unwrap(), profile);
            // Hasil tetap bisa di-decode dan membawa ICC yang sama.
            let decoded = decode_bytes(&bytes).unwrap();
            assert_eq!(decoded.icc_profile.unwrap(), profile);
            assert_eq!(decoded.image.dimensions(), (3, 2));
        }
        // ICC JPEG multi-segmen (>64 KB) tetap utuh.
        let big = synthetic_icc(70_000);
        let (bytes, copied) = encode_with_icc(&img, "jpeg", 90, Some(&big)).unwrap();
        assert!(copied);
        assert_eq!(extract_icc(&bytes, ImageFormat::Jpeg).unwrap(), big);
        // Profil rusak/tidak masuk akal tidak disalin.
        let (bytes, copied) = encode_with_icc(&img, "jpeg", 90, Some(b"bukan icc")).unwrap();
        assert!(!copied);
        assert!(extract_icc(&bytes, ImageFormat::Jpeg).is_none());
        // Format lain tidak menerima ICC.
        let (_, copied) = encode_with_icc(&img, "bmp", 90, Some(&synthetic_icc(560))).unwrap();
        assert!(!copied);
    }

    #[test]
    fn frame_gif_dihitung_tanpa_decode() {
        // GIF 1x1 dua frame dibangun manual.
        let mut gif = Vec::new();
        gif.extend_from_slice(b"GIF89a");
        gif.extend_from_slice(&[1, 0, 1, 0, 0x80, 0, 0]); // LSD, GCT 2 warna
        gif.extend_from_slice(&[0, 0, 0, 255, 255, 255]);
        for _ in 0..2 {
            gif.extend_from_slice(&[0x21, 0xF9, 4, 0, 10, 0, 0, 0]); // GCE
            gif.extend_from_slice(&[0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0]); // descriptor
            gif.extend_from_slice(&[2, 2, 0x44, 0x01, 0]); // data LZW
        }
        gif.push(0x3B);
        assert_eq!(gif_frame_count(&gif), Some(2));
        let decoded = decode_bytes(&gif).unwrap();
        assert_eq!(decoded.frame_count, Some(2));
        assert_eq!(decoded.format, "gif");
        assert_eq!(gif_frame_count(b"bukan gif"), None);
        // Fixture animasi tree bila ada.
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures-sintetis/animasi.gif");
        if path.exists() {
            let decoded = decode_path(&path).unwrap();
            assert!(decoded.frame_count.unwrap_or(0) > 1);
        }
    }

    #[test]
    fn catatan_webp_lossless_jujur() {
        assert!(format_note("webp").unwrap().contains("lossless"));
        assert!(format_note("jpeg").is_none());
        assert!(format_note("png").is_none());
    }
}
