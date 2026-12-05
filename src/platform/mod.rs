//! Platform integration. Unsupported features are reported instead of being
//! silently ignored, and documented in the README.

use std::path::Path;

use auto_launch::{AutoLaunchBuilder, WindowsEnableMode};

use crate::{APP_NAME, Result, SoftfernError};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

/// Enables or disables launching the application at system startup.
pub fn set_startup(enabled: bool) -> Result<()> {
    let executable = std::env::current_exe()?;
    let no_args: &[&str] = &[];
    let auto = AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(&executable.to_string_lossy())
        .set_args(no_args)
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()
        .map_err(|error| SoftfernError::Platform(error.to_string()))?;

    if enabled {
        auto.enable()
    } else {
        auto.disable()
    }
    .map_err(|error| SoftfernError::Platform(error.to_string()))
}

pub fn startup_supported() -> bool {
    cfg!(any(windows, target_os = "linux", target_os = "macos"))
}

pub fn tray_supported() -> bool {
    cfg!(any(windows, target_os = "linux", target_os = "macos"))
}

/// Window opacity is available on Windows and macOS. On Linux it depends on
/// the compositor, so Softfern keeps the window fully opaque there.
pub fn opacity_supported() -> bool {
    cfg!(any(windows, target_os = "macos"))
}

pub fn open_url(url: &str) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(SoftfernError::InvalidInput(
            "Only http(s) links can be opened".to_owned(),
        ));
    }
    open_path(url)
}

pub fn open_folder(path: &Path) -> Result<()> {
    if !path.exists() {
        std::fs::create_dir_all(path)?;
    }
    open_path(&path.to_string_lossy())
}

#[cfg(windows)]
fn open_path(target: &str) -> Result<()> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", target])
        .spawn()?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn open_path(target: &str) -> Result<()> {
    std::process::Command::new("xdg-open").arg(target).spawn()?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn open_path(target: &str) -> Result<()> {
    std::process::Command::new("open").arg(target).spawn()?;
    Ok(())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn open_path(_target: &str) -> Result<()> {
    Err(SoftfernError::Platform(
        "Opening external items is unsupported on this platform".to_owned(),
    ))
}

/// Builds a small RGBA application icon. Generated in code so the same
/// recognisable mark is used for windows and the system tray without an
/// external image decoder or runtime file lookup.
pub fn app_icon(size: u32) -> Vec<u8> {
    let size = size.clamp(16, 128);
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    let accent = (63u8, 125u8, 90u8);

    for y in 0..size {
        for x in 0..size {
            let nx = x as f32 / size as f32;
            let ny = y as f32 / size as f32;
            // Rounded-square badge.
            let in_badge = rounded_rect(nx, ny, 0.06, 0.06, 0.94, 0.94, 0.22);
            // Pale "page" with a folded corner.
            let in_page = rounded_rect(nx, ny, 0.27, 0.19, 0.73, 0.81, 0.07);
            let in_fold = nx > 0.62 && ny > 0.19 && nx + ny < 1.03;
            // Three green text lines.
            let line = (nx > 0.36 && nx < 0.65)
                && ((ny > 0.40 && ny < 0.46)
                    || (ny > 0.53 && ny < 0.59)
                    || (ny > 0.66 && ny < 0.72));
            let (r, g, b, a) = if in_badge {
                if in_fold {
                    (218, 233, 214, 255)
                } else if in_page {
                    if line {
                        (accent.0, accent.1, accent.2, 255)
                    } else {
                        (247, 250, 245, 255)
                    }
                } else {
                    (accent.0, accent.1, accent.2, 255)
                }
            } else {
                (0, 0, 0, 0)
            };
            let index = ((y * size + x) * 4) as usize;
            pixels[index] = r;
            pixels[index + 1] = g;
            pixels[index + 2] = b;
            pixels[index + 3] = a;
        }
    }
    pixels
}

fn rounded_rect(
    nx: f32,
    ny: f32,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    radius: f32,
) -> bool {
    if nx < left || nx > right || ny < top || ny > bottom {
        return false;
    }
    let cx = left + radius;
    let cy = top + radius;
    if nx < cx && ny < cy {
        return (nx - cx).powi(2) + (ny - cy).powi(2) <= radius.powi(2);
    }
    let cx2 = right - radius;
    if nx > cx2 && ny < cy {
        return (nx - cx2).powi(2) + (ny - cy).powi(2) <= radius.powi(2);
    }
    if nx < cx && ny > bottom - radius {
        return (nx - cx).powi(2) + (ny - (bottom - radius)).powi(2) <= radius.powi(2);
    }
    if nx > cx2 && ny > bottom - radius {
        return (nx - cx2).powi(2) + (ny - (bottom - radius)).powi(2) <= radius.powi(2);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_has_valid_dimensions_and_alpha() {
        let icon = app_icon(32);
        assert_eq!(icon.len(), 32 * 32 * 4);
        assert!(icon.iter().any(|byte| *byte != 0));
        assert!(icon.iter().skip(3).step_by(4).any(|alpha| *alpha < 255));
    }

    #[test]
    fn urls_are_validated() {
        assert!(open_url("javascript:alert(1)").is_err());
    }
}
