//! Pipeline gambar Rust: decode terbatas, proxy, tile, encode,
//! hash. UI tidak pernah memegang piksel penuh.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader, Limits};
use sha2::{Digest, Sha256};
use std::io::Cursor;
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
    pub image: DynamicImage,
    pub format: String,
}

/// Decode dari path. Format ditebak dari isi berkas, bukan ekstensi.
/// Berkas rusak menjadi Err per item, bukan panic.
pub fn decode_path(path: &Path) -> Result<Decoded, String> {
    let mut reader = ImageReader::open(path)
        .map_err(|e| format!("tidak bisa membuka berkas: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("tidak bisa membaca berkas: {e}"))?;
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
    Ok(Decoded {
        image,
        format: format_name(format).to_string(),
    })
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
    Ok(Decoded {
        image,
        format: format_name(format).to_string(),
    })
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

fn flatten_to_white(img: &DynamicImage) -> DynamicImage {
    if !img.color().has_alpha() {
        return DynamicImage::ImageRgb8(img.to_rgb8());
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = image::ImageBuffer::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p[3] as f32 / 255.0;
        let mix = |c: u8| (c as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        out.put_pixel(x, y, image::Rgb([mix(p[0]), mix(p[1]), mix(p[2])]));
    }
    DynamicImage::ImageRgb8(out)
}

/// Proxy sisi panjang maks 2048 sebagai data URL. JPEG bila tanpa
/// alpha supaya IPC ringan, PNG bila alpha harus terlihat.
/// Resize memakai image::imageops Triangle. fast_image_resize
/// dinilai ulang sesudah spike bila proxy terasa lambat.
pub fn proxy_data_url(img: &DynamicImage) -> Result<(String, u32, u32), String> {
    let (w, h) = img.dimensions();
    let long = w.max(h);
    let proxy = if long > PROXY_LONG_SIDE {
        let scale = PROXY_LONG_SIDE as f64 / long as f64;
        let nw = ((w as f64 * scale).round() as u32).max(1);
        let nh = ((h as f64 * scale).round() as u32).max(1);
        img.resize_exact(nw, nh, image::imageops::FilterType::Triangle)
    } else {
        img.clone()
    };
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
    fn berkas_rusak_gagal_tanpa_panic() {
        assert!(decode_bytes(&[0xff, 0xd8, 0x00, 0x01]).is_err());
        assert!(decode_bytes(b"bukan gambar sama sekali").is_err());
        assert!(decode_bytes(&[]).is_err());
    }
}
