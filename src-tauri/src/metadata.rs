//! Baca EXIF dasar untuk panel. Ekspor spike tidak menulis
//! metadata apa pun (allowlist kosong), jadi GPS tidak bocor.

use serde::Serialize;
use std::io::Cursor;
use std::path::Path;

#[derive(Clone, Debug, Default, Serialize)]
pub struct ExifInfo {
    pub orientation: Option<String>,
    /// Nilai Orientation mentah 1-8 (1 bila tidak ada). Orientasi
    /// sudah diterapkan ke piksel saat decode.
    pub orientation_value: u16,
    /// Jumlah frame untuk GIF animasi; None untuk format lain.
    /// Penampil/Editor menampilkan frame pertama.
    pub frame_count: Option<u32>,
    pub camera: Option<String>,
    pub datetime: Option<String>,
    pub has_gps: bool,
    /// Nilai GPS hanya diisi bila ada; UI menyembunyikannya
    /// secara bawaan dan hanya tampil atas perintah pengguna.
    pub gps_text: Option<String>,
}

pub fn read_exif_path(path: &Path) -> ExifInfo {
    match std::fs::read(path) {
        Ok(bytes) => read_exif_bytes(&bytes),
        Err(_) => ExifInfo {
            orientation_value: 1,
            ..ExifInfo::default()
        },
    }
}

pub fn read_exif_bytes(bytes: &[u8]) -> ExifInfo {
    let mut info = ExifInfo {
        orientation_value: crate::pipeline::exif_orientation(bytes),
        frame_count: crate::pipeline::gif_frame_count(bytes),
        ..ExifInfo::default()
    };
    let reader = exif::Reader::new();
    let parsed = match reader.read_from_container(&mut Cursor::new(bytes)) {
        Ok(p) => p,
        Err(_) => return info,
    };
    // Cari di semua IFD: tag GPS tinggal di GPS IFD, bukan PRIMARY.
    let get = |tag: exif::Tag| {
        parsed
            .fields()
            .find(|f| f.tag == tag)
            .map(|f| f.display_value().to_string())
    };
    info.orientation = get(exif::Tag::Orientation);
    let make = get(exif::Tag::Make);
    let model = get(exif::Tag::Model);
    info.camera = match (make, model) {
        (Some(a), Some(b)) => Some(format!("{a} {b}")),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    info.datetime = get(exif::Tag::DateTimeOriginal).or_else(|| get(exif::Tag::DateTime));
    let lat = get(exif::Tag::GPSLatitude);
    let lon = get(exif::Tag::GPSLongitude);
    info.has_gps = lat.is_some() || lon.is_some();
    if info.has_gps {
        info.gps_text = Some(format!(
            "{} {}",
            lat.unwrap_or_default(),
            lon.unwrap_or_default()
        ));
    }
    info
}

/// True bila byte gambar masih membawa tag GPS. Dipakai tes dan
/// laporan spike untuk membuktikan ekspor bawaan bersih.
pub fn bytes_have_gps(bytes: &[u8]) -> bool {
    read_exif_bytes(bytes).has_gps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::encode_image;
    use image::{DynamicImage, ImageBuffer, Rgba};

    #[test]
    fn ekspor_tanpa_gps() {
        let mut buf = ImageBuffer::new(16, 16);
        for p in buf.pixels_mut() {
            *p = Rgba([200, 100, 50, 255]);
        }
        let img = DynamicImage::ImageRgba8(buf);
        for format in ["jpeg", "png", "webp"] {
            let bytes = encode_image(&img, format, 90).unwrap();
            assert!(!bytes_have_gps(&bytes), "format {format} membawa GPS");
        }
    }

    #[test]
    fn fixture_gps_terbaca_dan_ekspor_bersih() {
        // Fixture sintetis dibuat scripts/buat-fixture.py dan
        // ikut tree. Bila tidak ada, tes ini dilewati dengan jujur.
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures-sintetis/exif-gps.jpg");
        if !path.exists() {
            return;
        }
        let info = read_exif_path(&path);
        assert!(info.has_gps, "fixture GPS sintetis harus terbaca");
        let decoded = crate::pipeline::decode_path(&path).unwrap();
        let out = encode_image(&decoded.image, "jpeg", 90).unwrap();
        assert!(!bytes_have_gps(&out), "ekspor fixture GPS harus bersih");
    }
}
