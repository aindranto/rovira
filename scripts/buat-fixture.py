#!/usr/bin/env python3
"""Buat fixture sintetis spike Rovira. Semua gambar buatan script,
tidak ada foto asli. Jalankan: python scripts/buat-fixture.py
Keluaran: tests/fixtures-sintetis/ (batch-100 untuk uji antre;
uji 1000 berkas dicatat untuk lapangan/CI, bukan di sini).
"""
import struct
from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "tests" / "fixtures-sintetis"
OUT.mkdir(parents=True, exist_ok=True)
BATCH = OUT / "batch-100"
BATCH.mkdir(exist_ok=True)


def gradient(w, h):
    small = Image.new("RGB", (256, 256))
    px = small.load()
    for y in range(256):
        for x in range(256):
            px[x, y] = (x, y, (x + y) // 2)
    return small.resize((w, h), Image.BICUBIC)


def decorate(img, text):
    d = ImageDraw.Draw(img, "RGBA")
    w, h = img.size
    d.ellipse([w * 0.7, h * 0.08, w * 0.92, h * 0.35], fill=(245, 197, 24, 255))
    d.polygon([(w * 0.05, h * 0.9), (w * 0.4, h * 0.35), (w * 0.75, h * 0.9)],
              fill=(20, 60, 50, 220))
    d.text((24, 24), text, fill=(255, 255, 255, 255))
    return img


def build_exif_gps_jpeg(base_jpeg: bytes) -> bytes:
    """Sisipkan APP1 EXIF sintetis: Make, Model, DateTime, GPS
    Jakarta kira-kira -6.2, 106.8. Koordinat sintetis untuk tes."""
    make = b"RoviraTest\x00"
    model = b"SpikeCam 1\x00"
    dt = b"2026:12:29 04:30:00\x00"
    # Tata letak TIFF little-endian:
    # header 8, IFD0 (4 entri), data string, GPS IFD (5 entri), rasional.
    ifd0_off = 8
    ifd0_size = 2 + 4 * 12 + 4
    data_off = ifd0_off + ifd0_size
    make_off = data_off
    model_off = make_off + len(make)
    dt_off = model_off + len(model)
    gps_off = dt_off + len(dt)
    if gps_off % 2:
        gps_off += 1
    gps_size = 2 + 5 * 12 + 4
    rat_off = gps_off + gps_size
    lat_rat_off = rat_off
    lon_rat_off = rat_off + 24

    def entry(tag, typ, count, value4):
        return struct.pack("<HHI", tag, typ, count) + value4

    def long_val(v):
        return struct.pack("<I", v)

    def ascii_inline(s):
        return s.ljust(4, b"\x00")[:4]

    tiff = bytearray()
    tiff += b"II" + struct.pack("<HI", 42, ifd0_off)
    tiff += struct.pack("<H", 4)
    tiff += entry(0x010F, 2, len(make), long_val(make_off))       # Make
    tiff += entry(0x0110, 2, len(model), long_val(model_off))     # Model
    tiff += entry(0x0132, 2, len(dt), long_val(dt_off))           # DateTime
    tiff += entry(0x8825, 4, 1, long_val(gps_off))                # GPSInfo
    tiff += struct.pack("<I", 0)
    tiff += make + model + dt
    while len(tiff) < gps_off:
        tiff += b"\x00"
    tiff += struct.pack("<H", 5)
    tiff += entry(0x0000, 1, 4, bytes([2, 3, 0, 0]))              # GPSVersionID
    tiff += entry(0x0001, 2, 2, ascii_inline(b"S\x00"))           # GPSLatitudeRef
    tiff += entry(0x0002, 5, 3, long_val(lat_rat_off))            # GPSLatitude
    tiff += entry(0x0003, 2, 2, ascii_inline(b"E\x00"))           # GPSLongitudeRef
    tiff += entry(0x0004, 5, 3, long_val(lon_rat_off))            # GPSLongitude
    tiff += struct.pack("<I", 0)
    # -6.2 = 6 + 12/60 ; 106.8 = 106 + 48/60
    for num, den in [(6, 1), (12, 1), (0, 1), (106, 1), (48, 1), (0, 1)]:
        tiff += struct.pack("<II", num, den)

    app1_payload = b"Exif\x00\x00" + bytes(tiff)
    app1 = b"\xff\xe1" + struct.pack(">H", len(app1_payload) + 2) + app1_payload
    assert base_jpeg[:2] == b"\xff\xd8"
    return base_jpeg[:2] + app1 + base_jpeg[2:]


def main():
    # 24 MP JPEG
    big = decorate(gradient(6000, 4000), "Rovira fixture 24MP sintetis")
    big.save(OUT / "besar-24mp.jpg", quality=88)

    # Panorama lebar
    decorate(gradient(8000, 1000), "panorama sintetis").save(
        OUT / "panorama.jpg", quality=88)

    # PNG transparan
    png = Image.new("RGBA", (800, 600), (0, 0, 0, 0))
    d = ImageDraw.Draw(png)
    d.ellipse([150, 100, 650, 500], fill=(245, 197, 24, 200))
    d.rectangle([300, 250, 500, 450], fill=(30, 90, 160, 160))
    png.save(OUT / "transparan.png")

    # Format lain
    base = decorate(gradient(640, 480), "fixture sintetis")
    base.save(OUT / "contoh.webp", quality=85)
    base.save(OUT / "contoh.bmp")
    base.save(OUT / "contoh.tiff")
    base.save(OUT / "contoh.jpg", quality=90)
    Image.new("RGB", (1, 1), (245, 197, 24)).save(OUT / "satu-piksel.png")

    # GIF animasi 12 frame
    frames = []
    for i in range(12):
        f = Image.new("RGB", (320, 240), (16, 18, 24))
        fd = ImageDraw.Draw(f)
        x = 20 + i * 22
        fd.ellipse([x, 90, x + 60, 150], fill=(245, 197, 24))
        frames.append(f)
    frames[0].save(OUT / "animasi.gif", save_all=True,
                   append_images=frames[1:], duration=100, loop=0)

    # EXIF GPS sintetis
    import io
    buf = io.BytesIO()
    base.save(buf, "JPEG", quality=90)
    (OUT / "exif-gps.jpg").write_bytes(build_exif_gps_jpeg(buf.getvalue()))

    # Berkas rusak dan terpotong
    (OUT / "rusak.jpg").write_bytes(b"\xff\xd8\xff\xe0bukan jpeg asli" * 8)
    good = (OUT / "contoh.jpg").read_bytes()
    (OUT / "terpotong.jpg").write_bytes(good[: len(good) // 3])
    (OUT / "bukan-gambar.txt").write_text("ini teks, bukan gambar\n", encoding="utf-8")

    # Batch 100 berkas kecil + 2 rusak di tengah
    for i in range(100):
        img = Image.new("RGB", (320, 240),
                        (i * 2 % 256, 120, 255 - i * 2 % 256))
        dd = ImageDraw.Draw(img)
        dd.text((12, 12), f"batch {i:03d}", fill=(255, 255, 255))
        img.save(BATCH / f"batch-{i:03d}.jpg", quality=85)
    (BATCH / "batch-rusak-1.jpg").write_bytes(b"rusak")
    (BATCH / "batch-rusak-2.png").write_bytes(b"\x89PNG rusak")

    for p in sorted(OUT.rglob("*")):
        if p.is_file():
            print(p.relative_to(OUT), p.stat().st_size)


if __name__ == "__main__":
    main()
