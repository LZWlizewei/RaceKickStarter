use crate::config::{generated_icons_dir, LaunchProfile};
use base64::Engine;
use image::imageops::{self, FilterType};
use image::{ImageFormat, Rgba, RgbaImage};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Pre-rendered `01-Apex` transparent badge overlays aligned to the top-left of each square frame.
const BADGE_OVERLAYS: [(u32, &[u8]); 10] = [
    (16, include_bytes!("../assets/badge/16.png")),
    (20, include_bytes!("../assets/badge/20.png")),
    (24, include_bytes!("../assets/badge/24.png")),
    (32, include_bytes!("../assets/badge/32.png")),
    (40, include_bytes!("../assets/badge/40.png")),
    (48, include_bytes!("../assets/badge/48.png")),
    (64, include_bytes!("../assets/badge/64.png")),
    (96, include_bytes!("../assets/badge/96.png")),
    (128, include_bytes!("../assets/badge/128.png")),
    (256, include_bytes!("../assets/badge/256.png")),
];

/// Resolves the icon source path for a profile: the primary step's executable takes precedence,
/// falling back to any manually selected icon file.
pub fn resolve_icon_source(profile: &LaunchProfile) -> Option<String> {
    if let Some(primary_id) = profile.primary_step_id.as_deref() {
        if let Some(step) = profile.steps.iter().find(|s| s.id == primary_id) {
            let exe = step.executable.trim();
            if !exe.is_empty() {
                return Some(exe.to_owned());
            }
        }
    }
    let manual = profile.icon_path.trim();
    if !manual.is_empty() {
        return Some(manual.to_owned());
    }
    None
}

/// Builds a multi-resolution `.ico` composited with the `01-Apex` Kickstarter badge layers.
/// Uses a content hash in the filename so Windows Explorer never displays a stale cached icon.
pub fn generate_profile_ico(
    profile: &LaunchProfile,
    sanitised_stem: &str,
) -> Result<Option<PathBuf>, String> {
    let Some(source) = resolve_icon_source(profile) else {
        return Ok(None);
    };
    let source_path = Path::new(&source);
    if !source_path.exists() {
        return Ok(None);
    }

    let extracted = extract_source_rgba(source_path)?;
    let ico_bytes = build_badged_ico_bytes(&extracted)?;
    let hash = fnv1a_32(&ico_bytes);

    let dir = generated_icons_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create icons directory: {e}"))?;

    // Remove previous generated icon files for this profile before writing the new hashed file.
    let old_exact = format!("{sanitised_stem}.ico");
    let old_prefix = format!("{sanitised_stem}-");
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name == old_exact || (name.starts_with(&old_prefix) && name.ends_with(".ico")) {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }

    let out_path = dir.join(format!("{sanitised_stem}-{hash:08x}.ico"));
    fs::write(&out_path, ico_bytes)
        .map_err(|e| format!("Failed to write composited icon: {e}"))?;
    Ok(Some(out_path))
}

fn fnv1a_32(data: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for &byte in data {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

/// Renders a clean 48 px PNG data URI of a source application's own icon (without Kickstarter badge).
pub fn preview_app_icon_data_uri(source_path: &str) -> Result<String, String> {
    const SIZE: u32 = 48;
    let path = Path::new(source_path.trim());
    if !path.exists() {
        return Err("Icon source file does not exist.".into());
    }
    let extracted = extract_source_rgba(path)?;
    let mut canvas = RgbaImage::from_pixel(SIZE, SIZE, Rgba([0, 0, 0, 0]));

    let (sw, sh) = (extracted.width().max(1) as f32, extracted.height().max(1) as f32);
    let scale = (SIZE as f32 / sw).min(SIZE as f32 / sh);
    let target_w = (sw * scale).round().max(1.0) as u32;
    let target_h = (sh * scale).round().max(1.0) as u32;
    let resized = imageops::resize(&extracted, target_w, target_h, FilterType::Lanczos3);

    let offset_x = ((SIZE - target_w) / 2) as i64;
    let offset_y = ((SIZE - target_h) / 2) as i64;
    imageops::overlay(&mut canvas, &resized, offset_x, offset_y);

    let mut png_bytes = Vec::new();
    canvas
        .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
        .map_err(|e| format!("Failed to encode application icon: {e}"))?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    Ok(format!("data:image/png;base64,{b64}"))
}

/// Renders a 128 px PNG data URI preview of a source icon composited with the `01-Apex` badge.
pub fn preview_badged_data_uri(source_path: &str) -> Result<String, String> {
    let path = Path::new(source_path.trim());
    if !path.exists() {
        return Err("Icon source file does not exist.".into());
    }
    let extracted = extract_source_rgba(path)?;
    let badge_128 = BADGE_OVERLAYS
        .iter()
        .find(|(sz, _)| *sz == 128)
        .expect("128 px badge asset exists")
        .1;
    let composited = compose_frame(&extracted, 128, badge_128)?;

    let mut png_bytes = Vec::new();
    composited
        .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
        .map_err(|e| format!("Failed to encode icon preview: {e}"))?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    Ok(format!("data:image/png;base64,{b64}"))
}

/// Extracts a clean RGBA icon image from an `.ico`, `.png`, `.exe`, `.lnk`, or `.url` file.
pub fn extract_source_rgba(path: &Path) -> Result<RgbaImage, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if ext == "ico" || ext == "png" {
        let img = image::open(path)
            .map_err(|e| format!("Failed to decode icon '{}': {e}", path.display()))?
            .to_rgba8();
        return Ok(trim_transparent_padding(&img));
    }

    // Steam desktop shortcuts (.url) declare their game icon via `IconFile=...`.
    if ext == "url" {
        if let Some(icon_file) = parse_url_icon_file(path) {
            if icon_file.exists() {
                return extract_source_rgba(&icon_file);
            }
        }
    }

    #[cfg(windows)]
    {
        let raw = extract_windows_shell_icon(path)?;
        Ok(trim_transparent_padding(&raw))
    }

    #[cfg(not(windows))]
    Err("Icon extraction from executables is only supported on Windows.".into())
}

/// Parses `IconFile=<path>` from a Windows `.url` internet shortcut (such as Steam game shortcuts).
fn parse_url_icon_file(path: &Path) -> Option<PathBuf> {
    let content = fs::read_to_string(path).ok()?;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some((key, value)) = trimmed.split_once('=') {
            if key.trim().eq_ignore_ascii_case("IconFile") {
                let val = value.trim().trim_matches('"');
                if !val.is_empty() {
                    return Some(PathBuf::from(val));
                }
            }
        }
    }
    None
}

#[cfg(windows)]
fn extract_windows_shell_icon(path: &Path) -> Result<RgbaImage, String> {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows::core::HSTRING;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
    use windows::Win32::UI::Shell::{
        SHGetFileInfoW, SHGetImageList, SHFILEINFOW, SHGFI_SYSICONINDEX, SHIL_JUMBO,
    };
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    unsafe {
        let com_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let needs_uninit = com_hr.is_ok();

        let result = (|| -> Result<RgbaImage, String> {
            let mut shfi = SHFILEINFOW::default();
            let h = SHGetFileInfoW(
                &HSTRING::from(path.as_os_str()),
                FILE_FLAGS_AND_ATTRIBUTES(0),
                Some(&mut shfi),
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_SYSICONINDEX,
            );
            if h == 0 {
                return Err(format!("Could not read shell icon for '{}'", path.display()));
            }

            let list: IImageList = SHGetImageList(SHIL_JUMBO as i32)
                .map_err(|e| format!("SHGetImageList failed: {e}"))?;
            let hicon = list
                .GetIcon(shfi.iIcon, ILD_TRANSPARENT.0)
                .map_err(|e| format!("Failed to extract icon handle: {e}"))?;

            let mut info = ICONINFO::default();
            let got_info = GetIconInfo(hicon, &mut info);
            let _ = DestroyIcon(hicon);
            got_info.map_err(|e| format!("GetIconInfo failed: {e}"))?;

            let extract_res = (|| -> Result<RgbaImage, String> {
                let mut bmp = BITMAP::default();
                let copied = GetObjectW(
                    HGDIOBJ(info.hbmColor.0),
                    size_of::<BITMAP>() as i32,
                    Some(&mut bmp as *mut BITMAP as *mut c_void),
                );
                if copied == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
                    return Err("Icon bitmap dimensions are invalid.".into());
                }

                let w = bmp.bmWidth as u32;
                let h = bmp.bmHeight as u32;
                let dc = CreateCompatibleDC(None);
                if dc.is_invalid() {
                    return Err("CreateCompatibleDC failed.".into());
                }

                let mut bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w as i32,
                        biHeight: -(h as i32), // Top-down rows
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };

                let mut pixels = vec![0u8; (w * h * 4) as usize];
                let rows = GetDIBits(
                    dc,
                    info.hbmColor,
                    0,
                    h,
                    Some(pixels.as_mut_ptr() as *mut c_void),
                    &mut bmi,
                    DIB_RGB_COLORS,
                );

                // Legacy non-alpha icons carry transparency in hbmMask; detect all-zero alpha.
                let has_alpha = pixels.as_chunks::<4>().0.iter().any(|px| px[3] != 0);
                if rows > 0 && !has_alpha && !info.hbmMask.is_invalid() {
                    let mut mask_pixels = vec![0u8; (w * h * 4) as usize];
                    let mask_rows = GetDIBits(
                        dc,
                        info.hbmMask,
                        0,
                        h,
                        Some(mask_pixels.as_mut_ptr() as *mut c_void),
                        &mut bmi,
                        DIB_RGB_COLORS,
                    );
                    if mask_rows > 0 {
                        for (px, mask) in pixels
                            .as_chunks_mut::<4>()
                            .0
                            .iter_mut()
                            .zip(mask_pixels.as_chunks::<4>().0.iter())
                        {
                            px[3] = if mask[0] == 0 { 255 } else { 0 };
                        }
                    }
                }

                let _ = DeleteDC(dc);

                if rows == 0 {
                    return Err("GetDIBits failed to read icon pixels.".into());
                }

                // Convert BGRA to RGBA.
                for px in pixels.as_chunks_mut::<4>().0 {
                    px.swap(0, 2);
                }

                RgbaImage::from_raw(w, h, pixels)
                    .ok_or_else(|| "Failed to construct RGBA icon image.".into())
            })();

            if !info.hbmColor.is_invalid() {
                let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
            }
            if !info.hbmMask.is_invalid() {
                let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
            }

            extract_res
        })();

        if needs_uninit {
            CoUninitialize();
        }
        result
    }
}

/// Crops away empty outer margins (common when Windows places 48 px icons inside a 256 px SHIL_JUMBO slot).
fn trim_transparent_padding(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let (mut min_x, mut min_y) = (w, h);
    let (mut max_x, mut max_y) = (0u32, 0u32);

    for (x, y, px) in img.enumerate_pixels() {
        if px[3] > 8 {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }

    if min_x > max_x || min_y > max_y {
        return img.clone();
    }

    let crop_w = max_x - min_x + 1;
    let crop_h = max_y - min_y + 1;
    imageops::crop_imm(img, min_x, min_y, crop_w, crop_h).to_image()
}

/// Scales the game icon into a `size × size` square and alpha-composites the matching `01-Apex`
/// badge overlay aligned to the top-left origin.
fn compose_frame(source: &RgbaImage, size: u32, badge_png: &[u8]) -> Result<RgbaImage, String> {
    let mut canvas = RgbaImage::from_pixel(size, size, Rgba([0, 0, 0, 0]));

    let (sw, sh) = (source.width().max(1) as f32, source.height().max(1) as f32);
    let scale = (size as f32 / sw).min(size as f32 / sh);
    let target_w = (sw * scale).round().max(1.0) as u32;
    let target_h = (sh * scale).round().max(1.0) as u32;
    let resized = imageops::resize(source, target_w, target_h, FilterType::Lanczos3);

    let offset_x = ((size - target_w) / 2) as i64;
    let offset_y = ((size - target_h) / 2) as i64;
    imageops::overlay(&mut canvas, &resized, offset_x, offset_y);

    let badge = image::load_from_memory_with_format(badge_png, ImageFormat::Png)
        .map_err(|e| format!("Failed to decode {size} px badge overlay: {e}"))?
        .to_rgba8();
    imageops::overlay(&mut canvas, &badge, 0, 0);

    Ok(canvas)
}

/// Encodes a valid 10-size Windows `.ico` using the per-size `01-Apex` badge overlays.
pub fn build_badged_ico_bytes(source: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut payloads: Vec<(u32, Vec<u8>)> = Vec::with_capacity(BADGE_OVERLAYS.len());

    for &(size, badge_png) in &BADGE_OVERLAYS {
        let frame = compose_frame(source, size, badge_png)?;
        let mut buf = Vec::new();
        frame
            .write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
            .map_err(|e| format!("Failed to encode {size} px icon frame: {e}"))?;
        payloads.push((size, buf));
    }

    let count = payloads.len() as u16;
    let mut out = Vec::new();
    // ICONDIR header
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset: u32 = 6 + 16 * u32::from(count);
    for (size, data) in &payloads {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0); // colour palette
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }

    for (_, data) in payloads {
        out.extend_from_slice(&data);
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composites_icon_with_apex_badges_and_writes_valid_ico() {
        let sample = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("icons")
            .join("icon.ico");
        let extracted = extract_source_rgba(&sample).unwrap();

        let bytes = build_badged_ico_bytes(&extracted).unwrap();
        // ICO header: reserved=0, type=1, count=10
        assert_eq!(&bytes[0..6], &[0, 0, 1, 0, 10, 0]);
    }

    #[test]
    fn parses_steam_url_icon_file() {
        let tmp = std::env::temp_dir().join("race_kickstarter_steam_test.url");
        fs::write(
            &tmp,
            "[InternetShortcut]\r\nURL=steam://rungameid/2399420\r\nIconIndex=0\r\nIconFile=C:\\Steam\\games\\lmu.ico\r\n",
        )
        .unwrap();
        assert_eq!(
            parse_url_icon_file(&tmp),
            Some(PathBuf::from(r"C:\Steam\games\lmu.ico"))
        );
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn encodes_clean_app_icon_preview_data_uri() {
        let sample = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("icons")
            .join("icon.ico");
        let uri = preview_app_icon_data_uri(&sample.to_string_lossy()).unwrap();
        assert!(uri.starts_with("data:image/png;base64,"));
    }

    #[cfg(windows)]
    #[test]
    fn extracts_icon_from_windows_executable() {
        let notepad = Path::new(r"C:\Windows\System32\notepad.exe");
        if notepad.exists() {
            let rgba = extract_source_rgba(notepad).unwrap();
            assert!(rgba.width() >= 16 && rgba.height() >= 16);
        }
    }
}
