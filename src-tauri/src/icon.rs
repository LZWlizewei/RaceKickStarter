use crate::config::{generated_icons_dir, LaunchProfile};
use base64::Engine;
use image::imageops::{self, FilterType};
use image::{ImageFormat, Rgba, RgbaImage};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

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

/// Builds a composited `KICKSTARTER`-badged `.ico` file for the profile and returns its path.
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
    let composited = compose_kickstarter_icon(&extracted);

    let dir = generated_icons_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create icons directory: {e}"))?;
    let out_path = dir.join(format!("{sanitised_stem}.ico"));
    write_multi_size_ico(&composited, &out_path)?;
    Ok(Some(out_path))
}

/// Renders a PNG data URI preview of a source application/icon composited with the KICKSTARTER base.
pub fn preview_badged_data_uri(source_path: &str) -> Result<String, String> {
    let path = Path::new(source_path.trim());
    if !path.exists() {
        return Err("Icon source file does not exist.".into());
    }
    let extracted = extract_source_rgba(path)?;
    let composited = compose_kickstarter_icon(&extracted);
    let preview = imageops::resize(&composited, 128, 128, FilterType::Lanczos3);

    let mut png_bytes = Vec::new();
    preview
        .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
        .map_err(|e| format!("Failed to encode icon preview: {e}"))?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    Ok(format!("data:image/png;base64,{b64}"))
}

/// Extracts a clean RGBA icon image from an `.ico`, `.exe`, or `.lnk` file.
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

    #[cfg(windows)]
    {
        let raw = extract_windows_shell_icon(path)?;
        Ok(trim_transparent_padding(&raw))
    }

    #[cfg(not(windows))]
    Err("Icon extraction from executables is only supported on Windows.".into())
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

/// Crops away empty outer margins (common when Windows places 48px icons inside a 256px SHIL_JUMBO slot).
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

/// Composites the extracted primary application icon above a crisp `KICKSTARTER` base layer.
pub fn compose_kickstarter_icon(source: &RgbaImage) -> RgbaImage {
    const SIZE: u32 = 256;
    let mut canvas = RgbaImage::from_pixel(SIZE, SIZE, Rgba([0, 0, 0, 0]));

    // 1. Draw the bottom KICKSTARTER deck plate (underneath layer).
    draw_rounded_deck(&mut canvas, 6, 184, 244, 66, 16);

    // 2. Render crisp bold "KICKSTARTER" lettering across the bottom deck.
    draw_kickstarter_label(&mut canvas, 206);

    // 3. Scale and centre the primary app icon cleanly above the deck, resting softly on top.
    let max_icon_w = 194.0f32;
    let max_icon_h = 186.0f32;
    let (sw, sh) = (source.width().max(1) as f32, source.height().max(1) as f32);
    let scale = (max_icon_w / sw).min(max_icon_h / sh);
    let target_w = (sw * scale).round().max(1.0) as u32;
    let target_h = (sh * scale).round().max(1.0) as u32;
    let resized = imageops::resize(source, target_w, target_h, FilterType::Lanczos3);

    let offset_x = ((SIZE - target_w) / 2) as i64;
    let offset_y = (188i64 - target_h as i64).max(4);

    // Subtle soft drop shadow underneath the app icon so the layered depth reads clearly.
    for (x, y, px) in resized.enumerate_pixels() {
        if px[3] == 0 {
            continue;
        }
        let sx = offset_x + x as i64;
        let sy = offset_y + y as i64 + 6;
        if sx >= 0 && sy >= 0 && sx < SIZE as i64 && sy < SIZE as i64 {
            let shadow_alpha = ((px[3] as f32) * 0.28) as u8;
            blend_pixel(&mut canvas, sx as u32, sy as u32, Rgba([0, 0, 0, shadow_alpha]));
        }
    }

    imageops::overlay(&mut canvas, &resized, offset_x, offset_y);
    canvas
}

fn draw_rounded_deck(img: &mut RgbaImage, left: i32, top: i32, width: i32, height: i32, radius: i32) {
    let right = left + width;
    let bottom = top + height;
    let r = radius as f32;

    for y in top..bottom {
        for x in left..right {
            let dist = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, left as f32, top as f32, right as f32, bottom as f32, r);
            if dist > 1.0 {
                continue;
            }
            let coverage = (1.0 - dist).clamp(0.0, 1.0);
            let t = ((y - top) as f32 / height as f32).clamp(0.0, 1.0);

            // Subtle dark slate gradient with an understated warm launch accent strip on the top rim.
            let mut colour = if y - top < 5 {
                let x_ratio = ((x - left) as f32 / width as f32).clamp(0.0, 1.0);
                let red = (255.0 - 10.0 * x_ratio) as u8;
                let green = (69.0 + 90.0 * x_ratio) as u8;
                let blue = (58.0 - 48.0 * x_ratio) as u8;
                [red, green, blue]
            } else {
                let shade = (32.0 - 12.0 * t) as u8;
                [shade, shade + 1, shade + 4]
            };

            // Crisp hairline border so the badge remains legible on both light and dark wallpapers.
            if dist > -2.0 {
                colour = [
                    colour[0].saturating_add(38),
                    colour[1].saturating_add(38),
                    colour[2].saturating_add(44),
                ];
            }

            let alpha = (coverage * 248.0) as u8;
            blend_pixel(img, x as u32, y as u32, Rgba([colour[0], colour[1], colour[2], alpha]));
        }
    }
}

fn rounded_rect_sdf(px: f32, py: f32, left: f32, top: f32, right: f32, bottom: f32, radius: f32) -> f32 {
    let cx = (left + right) * 0.5;
    let cy = (top + bottom) * 0.5;
    let hx = (right - left) * 0.5 - radius;
    let hy = (bottom - top) * 0.5 - radius;
    let dx = (px - cx).abs() - hx;
    let dy = (py - cy).abs() - hy;
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    let inside = dx.max(dy).min(0.0);
    outside + inside - radius
}

fn draw_kickstarter_label(img: &mut RgbaImage, top_y: u32) {
    const LABEL: &str = "KICKSTARTER";
    const SCALE_X: u32 = 3;
    const SCALE_Y: u32 = 4;
    const GAP: u32 = 4;

    let total_width: u32 = LABEL
        .chars()
        .map(|ch| glyph_width(ch) * SCALE_X)
        .sum::<u32>()
        + GAP * (LABEL.len() as u32 - 1);

    let mut cursor_x = (img.width() - total_width) / 2;

    for ch in LABEL.chars() {
        let rows = glyph_bitmap(ch);
        let cols = glyph_width(ch);
        for (ry, &bits) in rows.iter().enumerate() {
            for rx in 0..cols {
                if (bits >> (cols - 1 - rx)) & 1 == 1 {
                    let base_x = cursor_x + rx * SCALE_X;
                    let base_y = top_y + (ry as u32) * SCALE_Y;
                    for dy in 0..SCALE_Y {
                        for dx in 0..SCALE_X {
                            // Subtle 1px dark shadow for legibility
                            blend_pixel(
                                img,
                                base_x + dx,
                                base_y + dy + 2,
                                Rgba([0, 0, 0, 120]),
                            );
                            blend_pixel(
                                img,
                                base_x + dx,
                                base_y + dy,
                                Rgba([248, 250, 252, 255]),
                            );
                        }
                    }
                }
            }
        }
        cursor_x += cols * SCALE_X + GAP;
    }
}

fn glyph_width(ch: char) -> u32 {
    if ch == 'I' { 3 } else { 5 }
}

fn glyph_bitmap(ch: char) -> [u8; 7] {
    match ch {
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b010, 0b010, 0b111],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        _ => [0; 7],
    }
}

fn blend_pixel(img: &mut RgbaImage, x: u32, y: u32, src: Rgba<u8>) {
    if x >= img.width() || y >= img.height() || src[3] == 0 {
        return;
    }
    let dst = img.get_pixel(x, y);
    let sa = src[3] as f32 / 255.0;
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return;
    }
    let blend = |sc: u8, dc: u8| -> u8 {
        ((sc as f32 * sa + dc as f32 * da * (1.0 - sa)) / out_a).round() as u8
    };
    img.put_pixel(
        x,
        y,
        Rgba([
            blend(src[0], dst[0]),
            blend(src[1], dst[1]),
            blend(src[2], dst[2]),
            (out_a * 255.0).round() as u8,
        ]),
    );
}

/// Writes a valid multi-resolution Windows `.ico` containing PNG frames at standard shell sizes.
pub fn write_multi_size_ico(img_256: &RgbaImage, out_path: &Path) -> Result<(), String> {
    const SIZES: [u32; 5] = [16, 32, 48, 64, 256];
    let mut payloads: Vec<(u32, Vec<u8>)> = Vec::with_capacity(SIZES.len());

    for size in SIZES {
        let frame = if size == img_256.width() && size == img_256.height() {
            img_256.clone()
        } else {
            imageops::resize(img_256, size, size, FilterType::Lanczos3)
        };
        let mut buf = Vec::new();
        frame
            .write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
            .map_err(|e| format!("Failed to encode {size}px icon frame: {e}"))?;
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

    fs::write(out_path, out).map_err(|e| format!("Failed to write composited icon: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composites_icon_with_kickstarter_deck_and_writes_valid_ico() {
        let sample = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("icons")
            .join("icon.ico");
        let extracted = extract_source_rgba(&sample).unwrap();
        let composited = compose_kickstarter_icon(&extracted);
        assert_eq!(composited.dimensions(), (256, 256));
        // Confirm the bottom KICKSTARTER deck is opaque.
        assert!(composited.get_pixel(128, 220)[3] > 200);

        let out = std::env::temp_dir().join("race_kickstarter_composited_test.ico");
        write_multi_size_ico(&composited, &out).unwrap();
        let bytes = fs::read(&out).unwrap();
        // ICO header: reserved=0, type=1, count=5
        assert_eq!(&bytes[0..6], &[0, 0, 1, 0, 5, 0]);
        let _ = fs::remove_file(&out);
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
