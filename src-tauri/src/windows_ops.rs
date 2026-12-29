//! Operasi Windows 0.9: screen capture (GDI) dan integrasi
//! Explorer opsional (menu konteks + Open with). Keduanya hanya
//! berjalan atas perintah eksplisit pengguna dari UI; tidak ada
//! yang dipasang diam-diam. Di luar Windows fungsi mengembalikan
//! galat jujur.
//!
//! Print memakai dialog cetak sistem lewat WebView2
//! (window.print di UI) dengan gambar resolusi penuh dari perintah
//! print_data_url, jadi tidak ada kode print di modul ini.

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct CaptureResult {
    /// PNG base64 hasil tangkapan.
    pub base64_png: String,
    pub width: u32,
    pub height: u32,
    pub mode: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExplorerStatus {
    pub supported: bool,
    pub context_menu: bool,
    pub file_assoc: bool,
    pub note: String,
}

/// Validasi wilayah tangkapan. Murni, diuji di semua platform.
pub fn validate_region(x: i32, y: i32, w: u32, h: u32) -> Result<(i32, i32, u32, u32), String> {
    if w == 0 || h == 0 {
        return Err("wilayah tangkapan tidak boleh kosong".to_string());
    }
    if w > 16_384 || h > 16_384 || (w as u64) * (h as u64) > 100_000_000 {
        return Err("wilayah tangkapan terlalu besar".to_string());
    }
    if x < -32_768 || x > 32_768 || y < -32_768 || y > 32_768 {
        return Err("posisi wilayah tangkapan di luar layar wajar".to_string());
    }
    Ok((x, y, w, h))
}

/// Rencana perintah reg.exe untuk integrasi Explorer. Murni
/// supaya bisa diuji tanpa menyentuh registry sungguhan.
/// Asosiasi hanya menambah Rovira ke daftar "Open with"
/// (OpenWithProgids); aplikasi bawaan pengguna tidak diubah.
pub fn registry_plan(context_menu: bool, file_assoc: bool, exe_path: &str) -> Vec<Vec<String>> {
    let command = format!("\"{exe_path}\" \"%1\"");
    let mut plan: Vec<Vec<String>> = Vec::new();
    let add = |plan: &mut Vec<Vec<String>>, key: &str, value_name: Option<&str>, data: &str| {
        let mut args = vec![
            "add".to_string(),
            key.to_string(),
            "/f".to_string(),
        ];
        match value_name {
            Some(name) => {
                args.push("/v".to_string());
                args.push(name.to_string());
            }
            None => args.push("/ve".to_string()),
        }
        args.push("/t".to_string());
        args.push("REG_SZ".to_string());
        args.push("/d".to_string());
        args.push(data.to_string());
        plan.push(args);
    };
    let delete = |plan: &mut Vec<Vec<String>>, key: &str| {
        plan.push(vec![
            "delete".to_string(),
            key.to_string(),
            "/f".to_string(),
        ]);
    };

    const CONTEXT_KEYS: &[&str] = &[
        r"HKCU\Software\Classes\*\shell\Rovira",
        r"HKCU\Software\Classes\Directory\shell\Rovira",
    ];
    if context_menu {
        for key in CONTEXT_KEYS {
            add(&mut plan, key, None, "Buka dengan Rovira");
            add(&mut plan, key, Some("Icon"), exe_path);
            add(&mut plan, &format!(r"{key}\command"), None, &command);
        }
    } else {
        for key in CONTEXT_KEYS {
            delete(&mut plan, key);
        }
    }

    const EXTENSIONS: &[&str] = &[".jpg", ".jpeg", ".png", ".webp", ".bmp", ".tif", ".tiff", ".gif"];
    if file_assoc {
        add(
            &mut plan,
            r"HKCU\Software\Classes\Rovira.Image",
            None,
            "Gambar Rovira",
        );
        add(
            &mut plan,
            r"HKCU\Software\Classes\Rovira.Image\DefaultIcon",
            None,
            exe_path,
        );
        add(
            &mut plan,
            r"HKCU\Software\Classes\Rovira.Image\shell\open\command",
            None,
            &command,
        );
        for ext in EXTENSIONS {
            add(
                &mut plan,
                &format!(r"HKCU\Software\Classes\{ext}\OpenWithProgids"),
                Some("Rovira.Image"),
                "",
            );
        }
    } else {
        delete(&mut plan, r"HKCU\Software\Classes\Rovira.Image");
        for ext in EXTENSIONS {
            plan.push(vec![
                "delete".to_string(),
                format!(r"HKCU\Software\Classes\{ext}\OpenWithProgids"),
                "/v".to_string(),
                "Rovira.Image".to_string(),
                "/f".to_string(),
            ]);
        }
    }
    plan
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;

    type Hwnd = *mut c_void;
    type Hdc = *mut c_void;
    type Hbitmap = *mut c_void;

    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bit_count: u16,
        compression: u32,
        size_image: u32,
        x_pels_per_meter: i32,
        y_pels_per_meter: i32,
        clr_used: u32,
        clr_important: u32,
    }

    #[repr(C)]
    struct BitmapInfo {
        header: BitmapInfoHeader,
        colors: [u32; 3],
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetDC(hwnd: Hwnd) -> Hdc;
        fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
        fn GetForegroundWindow() -> Hwnd;
        fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn GetSystemMetrics(index: i32) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
        fn CreateCompatibleBitmap(hdc: Hdc, w: i32, h: i32) -> Hbitmap;
        fn SelectObject(hdc: Hdc, obj: *mut c_void) -> *mut c_void;
        fn DeleteObject(obj: *mut c_void) -> i32;
        fn DeleteDC(hdc: Hdc) -> i32;
        fn BitBlt(
            dest: Hdc,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            src: Hdc,
            sx: i32,
            sy: i32,
            rop: u32,
        ) -> i32;
        fn GetDIBits(
            hdc: Hdc,
            bitmap: Hbitmap,
            start: u32,
            lines: u32,
            bits: *mut c_void,
            info: *mut BitmapInfo,
            usage: u32,
        ) -> i32;
    }

    const SRCCOPY: u32 = 0x00CC_0020;
    const CAPTUREBLT: u32 = 0x4000_0000;
    const SM_XVIRTUALSCREEN: i32 = 76;
    const SM_YVIRTUALSCREEN: i32 = 77;
    const SM_CXVIRTUALSCREEN: i32 = 78;
    const SM_CYVIRTUALSCREEN: i32 = 79;

    pub fn capture(
        mode: &str,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        delay_ms: u32,
    ) -> Result<CaptureResult, String> {
        if delay_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(
                delay_ms.min(10_000) as u64,
            ));
        }
        let (mut rx, mut ry, mut rw, mut rh) = (x, y, w, h);
        unsafe {
            match mode {
                "screen" => {
                    rx = GetSystemMetrics(SM_XVIRTUALSCREEN);
                    ry = GetSystemMetrics(SM_YVIRTUALSCREEN);
                    rw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1) as u32;
                    rh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1) as u32;
                }
                "window" => {
                    let hwnd = GetForegroundWindow();
                    if hwnd.is_null() {
                        return Err("tidak ada jendela aktif".to_string());
                    }
                    let mut rect = Rect::default();
                    if GetWindowRect(hwnd, &mut rect) == 0 {
                        return Err("posisi jendela aktif tidak terbaca".to_string());
                    }
                    rx = rect.left;
                    ry = rect.top;
                    rw = (rect.right - rect.left).max(1) as u32;
                    rh = (rect.bottom - rect.top).max(1) as u32;
                }
                "region" => {}
                other => return Err(format!("mode tangkapan {other} tidak dikenal")),
            }
        }
        let (rx, ry, rw, rh) = validate_region(rx, ry, rw, rh)?;
        let pixels = capture_pixels(rx, ry, rw, rh)?;
        let img = image::DynamicImage::ImageRgba8(
            image::ImageBuffer::from_raw(rw, rh, pixels)
                .ok_or_else(|| "hasil tangkapan tidak valid".to_string())?,
        );
        let png = crate::pipeline::encode_image(&img, "png", 100)?;
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        Ok(CaptureResult {
            base64_png: STANDARD.encode(&png),
            width: rw,
            height: rh,
            mode: mode.to_string(),
            note: "Tangkapan layar lokal, tidak diunggah. Periksa isi sebelum membagikan."
                .to_string(),
        })
    }

    fn capture_pixels(x: i32, y: i32, w: u32, h: u32) -> Result<Vec<u8>, String> {
        unsafe {
            let screen_dc = GetDC(std::ptr::null_mut());
            if screen_dc.is_null() {
                return Err("layar tidak bisa diakses (GetDC gagal)".to_string());
            }
            let mem_dc = CreateCompatibleDC(screen_dc);
            let bitmap = CreateCompatibleBitmap(screen_dc, w as i32, h as i32);
            if mem_dc.is_null() || bitmap.is_null() {
                if !mem_dc.is_null() {
                    DeleteDC(mem_dc);
                }
                if !bitmap.is_null() {
                    DeleteObject(bitmap);
                }
                ReleaseDC(std::ptr::null_mut(), screen_dc);
                return Err("bitmap tangkapan tidak bisa dibuat".to_string());
            }
            let old = SelectObject(mem_dc, bitmap);
            let blit_ok = BitBlt(
                mem_dc,
                0,
                0,
                w as i32,
                h as i32,
                screen_dc,
                x,
                y,
                SRCCOPY | CAPTUREBLT,
            );
            let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
            let mut info = BitmapInfo {
                header: BitmapInfoHeader {
                    size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    width: w as i32,
                    // Tinggi negatif = baris atas dulu.
                    height: -(h as i32),
                    planes: 1,
                    bit_count: 32,
                    compression: 0, // BI_RGB
                    size_image: 0,
                    x_pels_per_meter: 0,
                    y_pels_per_meter: 0,
                    clr_used: 0,
                    clr_important: 0,
                },
                colors: [0; 3],
            };
            let lines = if blit_ok != 0 {
                GetDIBits(
                    mem_dc,
                    bitmap,
                    0,
                    h,
                    bgra.as_mut_ptr() as *mut c_void,
                    &mut info,
                    0, // DIB_RGB_COLORS
                )
            } else {
                0
            };
            SelectObject(mem_dc, old);
            DeleteObject(bitmap);
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
            if blit_ok == 0 || lines == 0 {
                return Err(
                    "tangkapan layar gagal; jendela terlindungi DRM memang tidak bisa ditangkap"
                        .to_string(),
                );
            }
            // BGRA -> RGBA, alpha dipaksa penuh.
            for chunk in bgra.chunks_exact_mut(4) {
                chunk.swap(0, 2);
                chunk[3] = 255;
            }
            Ok(bgra)
        }
    }

    fn reg(args: &[String]) -> Result<(), String> {
        let status = std::process::Command::new("reg")
            .args(args)
            .status()
            .map_err(|e| format!("reg.exe tidak bisa dijalankan: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("reg.exe gagal untuk: {}", args.join(" ")))
        }
    }

    fn reg_key_exists(key: &str) -> bool {
        std::process::Command::new("reg")
            .args(["query", key])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    pub fn explorer_status() -> ExplorerStatus {
        ExplorerStatus {
            supported: true,
            context_menu: reg_key_exists(r"HKCU\Software\Classes\*\shell\Rovira"),
            file_assoc: reg_key_exists(r"HKCU\Software\Classes\Rovira.Image"),
            note: "Integrasi Explorer per pengguna (HKCU), bisa dimatikan kapan saja. \
                   Asosiasi hanya menambah daftar Open with, aplikasi bawaan tidak diubah."
                .to_string(),
        }
    }

    pub fn set_explorer(context_menu: bool, file_assoc: bool) -> Result<ExplorerStatus, String> {
        let exe = std::env::current_exe()
            .map_err(|e| format!("lokasi Rovira tidak diketahui: {e}"))?;
        let exe_text = exe.to_string_lossy().to_string();
        let mut first_error: Option<String> = None;
        for args in registry_plan(context_menu, file_assoc, &exe_text) {
            // Hapus kunci yang memang tidak ada bukan galat.
            if let Err(e) = reg(&args) {
                if args.first().map(|s| s.as_str()) != Some("delete") && first_error.is_none() {
                    first_error = Some(e);
                }
            }
        }
        if let Some(e) = first_error {
            return Err(e);
        }
        Ok(explorer_status())
    }
}

/// Tangkapan layar. mode: screen | window | region.
/// Hanya atas perintah pengguna; UI meminta konfirmasi dulu.
pub fn capture_screen(
    mode: &str,
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    delay_ms: u32,
) -> Result<CaptureResult, String> {
    #[cfg(windows)]
    {
        win::capture(mode, x, y, w, h, delay_ms)
    }
    #[cfg(not(windows))]
    {
        let _ = (mode, x, y, w, h, delay_ms);
        Err("screen capture hanya tersedia di Windows pada Dev ini".to_string())
    }
}

pub fn explorer_status() -> ExplorerStatus {
    #[cfg(windows)]
    {
        win::explorer_status()
    }
    #[cfg(not(windows))]
    {
        ExplorerStatus {
            supported: false,
            context_menu: false,
            file_assoc: false,
            note: "Integrasi Explorer hanya tersedia di Windows.".to_string(),
        }
    }
}

pub fn set_explorer_integration(
    context_menu: bool,
    file_assoc: bool,
) -> Result<ExplorerStatus, String> {
    #[cfg(windows)]
    {
        win::set_explorer(context_menu, file_assoc)
    }
    #[cfg(not(windows))]
    {
        let _ = (context_menu, file_assoc);
        Err("integrasi Explorer hanya tersedia di Windows".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wilayah_tangkapan_divalidasi() {
        assert!(validate_region(0, 0, 800, 600).is_ok());
        assert!(validate_region(-1920, 0, 1920, 1080).is_ok());
        assert!(validate_region(0, 0, 0, 600).is_err());
        assert!(validate_region(0, 0, 20000, 600).is_err());
        assert!(validate_region(99999, 0, 100, 100).is_err());
    }

    #[test]
    fn rencana_registry_tidak_memaksa_bawaan() {
        let plan = registry_plan(true, true, r"C:\Rovira\rovira.exe");
        let flat = plan
            .iter()
            .map(|args| args.join(" "))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(flat.contains(r"HKCU\Software\Classes\*\shell\Rovira"));
        assert!(flat.contains("Buka dengan Rovira"));
        assert!(flat.contains(r#""C:\Rovira\rovira.exe" "%1""#));
        assert!(flat.contains("OpenWithProgids"));
        // Tidak menyentuh UserChoice / aplikasi bawaan.
        assert!(!flat.contains("UserChoice"));
        assert!(!flat.contains("HKLM"), "harus per pengguna HKCU saja");

        let off = registry_plan(false, false, r"C:\Rovira\rovira.exe");
        assert!(off.iter().all(|args| args[0] == "delete"));
        assert!(off
            .iter()
            .any(|args| args.join(" ").contains("Rovira.Image")));
    }

    #[test]
    fn status_explorer_jujur_di_luar_windows() {
        let status = explorer_status();
        #[cfg(not(windows))]
        {
            assert!(!status.supported);
            assert!(capture_screen("screen", 0, 0, 10, 10, 0).is_err());
            assert!(set_explorer_integration(true, true).is_err());
        }
        #[cfg(windows)]
        assert!(status.supported);
    }
}
