//! Monitor mode discovery and temporary display-mode switching.
//!
//! Windows uses `EnumDisplaySettingsW` / `ChangeDisplaySettingsExW` so the
//! Full Screen window mode can switch resolution and refresh rate, then restore
//! the original desktop mode when leaving Full Screen or closing the app.
//! Other platforms expose fallback presets and keep the desktop mode unchanged.

use gpui::Window;

/// Standard resolutions surfaced in Settings → Display when the display reports
/// them (or as fallback presets when enumeration is unavailable).
pub const COMMON_RESOLUTIONS: &[(u32, u32)] = &[
    (1280, 720),
    (1280, 800),
    (1366, 768),
    (1440, 900),
    (1600, 900),
    (1920, 1080),
    (1920, 1200),
    (2560, 1440),
    (2560, 1600),
    (3840, 2160),
];

/// Minimum windowed size supported by the app layout.
pub const MIN_WINDOW_WIDTH: u32 = 1120;
pub const MIN_WINDOW_HEIGHT: u32 = 720;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    /// Refresh rate in Hz; `0` means the platform did not report one.
    pub refresh_hz: u32,
}

impl DisplayMode {
    pub fn label(&self) -> String {
        if self.refresh_hz > 0 {
            format!("{}×{} @ {} Hz", self.width, self.height, self.refresh_hz)
        } else {
            format!("{}×{}", self.width, self.height)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DisplayInfo {
    pub current: Option<DisplayMode>,
    pub modes: Vec<DisplayMode>,
}

impl DisplayInfo {
    /// Unique resolutions promoted to resolution chips. Uses standard presets
    /// that the monitor actually reports, falling back to the largest unique
    /// reported modes if none of the common ones match.
    pub fn resolution_options(&self) -> Vec<(u32, u32)> {
        let mut available: Vec<(u32, u32)> = self
            .modes
            .iter()
            .filter(|m| m.width >= MIN_WINDOW_WIDTH && m.height >= MIN_WINDOW_HEIGHT)
            .map(|m| (m.width, m.height))
            .collect();
        available.sort_unstable();
        available.dedup();

        let mut out: Vec<(u32, u32)> = COMMON_RESOLUTIONS
            .iter()
            .copied()
            .filter(|res| available.contains(res))
            .collect();
        if out.is_empty() {
            out = available;
            if out.len() > 8 {
                out = out.split_off(out.len() - 8);
            }
        }
        if let Some(current) = self.current
            && (current.width, current.height) != (0, 0)
            && !out.contains(&(current.width, current.height))
            && current.width >= MIN_WINDOW_WIDTH
            && current.height >= MIN_WINDOW_HEIGHT
        {
            out.push((current.width, current.height));
            out.sort_unstable();
        }
        out
    }

    /// Refresh rates available for a resolution; `None` means the current
    /// desktop resolution.
    pub fn refresh_rates(&self, width: u32, height: u32) -> Vec<u32> {
        let (w, h) = self.target_dims(width, height);
        let mut rates: Vec<u32> = self
            .modes
            .iter()
            .filter(|m| m.width == w && m.height == h && m.refresh_hz > 0)
            .map(|m| m.refresh_hz)
            .collect();
        rates.sort_unstable();
        rates.dedup();
        rates
    }

    pub fn supports_refresh(&self, width: u32, height: u32, refresh_hz: u32) -> bool {
        refresh_hz == 0
            || (width > 0
                && height > 0
                && self
                    .modes
                    .iter()
                    .any(|m| m.width == width && m.height == height && m.refresh_hz == refresh_hz))
    }

    fn target_dims(&self, width: u32, height: u32) -> (u32, u32) {
        if width > 0 && height > 0 {
            (width, height)
        } else if let Some(current) = self.current {
            (current.width, current.height)
        } else {
            (0, 0)
        }
    }

    pub fn current_label(&self) -> String {
        match self.current {
            Some(mode) => mode.label(),
            None => "Unknown display mode".to_string(),
        }
    }
}

fn fallback_modes() -> Vec<DisplayMode> {
    let mut modes = Vec::new();
    for &(w, h) in COMMON_RESOLUTIONS {
        if w < MIN_WINDOW_WIDTH || h < MIN_WINDOW_HEIGHT {
            continue;
        }
        for hz in [60, 75, 120, 144] {
            modes.push(DisplayMode {
                width: w,
                height: h,
                refresh_hz: hz,
            });
        }
    }
    modes
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    use std::sync::Mutex;
    use windows::Win32::Foundation::{HWND, POINT};
    use windows::Win32::Graphics::Gdi::{
        CDS_FULLSCREEN, CDS_TEST, CDS_TYPE, ChangeDisplaySettingsExW, DEVMODEW, DISP_CHANGE,
        DISP_CHANGE_BADDUALVIEW, DISP_CHANGE_BADFLAGS, DISP_CHANGE_BADMODE, DISP_CHANGE_BADPARAM,
        DISP_CHANGE_FAILED, DISP_CHANGE_NOTUPDATED, DISP_CHANGE_RESTART,
        DISP_CHANGE_SUCCESSFUL, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE,
        EnumDisplaySettingsW, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
        MONITORINFOEXW, MonitorFromPoint, MonitorFromWindow,
    };
    use windows::core::PCWSTR;

    struct SavedMode {
        device: [u16; 32],
        mode: DEVMODEW,
    }

    static SAVED_MODE: Mutex<Option<SavedMode>> = Mutex::new(None);

    fn hwnd_for(window: &Window) -> Option<HWND> {
        // `Window` has an inherent `window_handle()` returning GPUI's own handle,
        // so call the raw-window-handle trait explicitly.
        let handle = HasWindowHandle::window_handle(window).ok()?;
        match handle.as_raw() {
            RawWindowHandle::Win32(win32) => Some(HWND(win32.hwnd.get() as *mut c_void)),
            _ => None,
        }
    }

    fn device_from_monitor(monitor: windows::Win32::Graphics::Gdi::HMONITOR) -> Option<[u16; 32]> {
        if monitor.0.is_null() {
            return None;
        }
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        let ok = unsafe { GetMonitorInfoW(monitor, &mut info.monitorInfo) };
        ok.as_bool().then_some(info.szDevice)
    }

    fn device_for_window(window: &Window) -> Option<[u16; 32]> {
        let hwnd = hwnd_for(window)?;
        let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        device_from_monitor(monitor)
    }

    fn primary_device() -> Option<[u16; 32]> {
        let monitor = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
        device_from_monitor(monitor)
    }

    fn blank_devmode() -> DEVMODEW {
        let mut dm = DEVMODEW::default();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        dm
    }

    fn current_devmode(device: &[u16; 32]) -> Option<DEVMODEW> {
        let mut dm = blank_devmode();
        let ok = unsafe {
            EnumDisplaySettingsW(PCWSTR(device.as_ptr()), ENUM_CURRENT_SETTINGS, &mut dm)
        };
        ok.as_bool().then_some(dm)
    }

    fn mode_from_devmode(dm: &DEVMODEW) -> DisplayMode {
        DisplayMode {
            width: dm.dmPelsWidth,
            height: dm.dmPelsHeight,
            refresh_hz: if dm.dmDisplayFrequency <= 1 {
                0
            } else {
                dm.dmDisplayFrequency
            },
        }
    }

    fn enumerate_modes(device: &[u16; 32]) -> Vec<DisplayMode> {
        let mut out = Vec::new();
        let mut index = 0u32;
        loop {
            let mut dm = blank_devmode();
            let ok = unsafe {
                EnumDisplaySettingsW(
                    PCWSTR(device.as_ptr()),
                    ENUM_DISPLAY_SETTINGS_MODE(index),
                    &mut dm,
                )
            };
            if !ok.as_bool() {
                break;
            }
            index += 1;
            let mode = mode_from_devmode(&dm);
            if mode.width < MIN_WINDOW_WIDTH
                || mode.height < MIN_WINDOW_HEIGHT
                || mode.refresh_hz == 0
                || (dm.dmBitsPerPel != 32 && dm.dmBitsPerPel != 0)
            {
                continue;
            }
            if !out.contains(&mode) {
                out.push(mode);
            }
        }
        out.sort();
        out
    }

    fn find_target_devmode(
        device: &[u16; 32],
        width: u32,
        height: u32,
        refresh_hz: u32,
        current_hz: u32,
    ) -> Option<DEVMODEW> {
        let mut best: Option<(u32, DEVMODEW)> = None;
        let mut index = 0u32;
        loop {
            let mut dm = blank_devmode();
            let ok = unsafe {
                EnumDisplaySettingsW(
                    PCWSTR(device.as_ptr()),
                    ENUM_DISPLAY_SETTINGS_MODE(index),
                    &mut dm,
                )
            };
            if !ok.as_bool() {
                break;
            }
            index += 1;
            if dm.dmPelsWidth != width
                || dm.dmPelsHeight != height
                || (dm.dmBitsPerPel != 32 && dm.dmBitsPerPel != 0)
            {
                continue;
            }
            let hz = dm.dmDisplayFrequency;
            if refresh_hz > 0 {
                if hz == refresh_hz {
                    return Some(dm);
                }
            } else {
                // Auto: prefer the desktop's refresh rate when supported,
                // otherwise the highest available rate for this resolution.
                let score = if current_hz > 0 && hz == current_hz {
                    u32::MAX
                } else {
                    hz
                };
                if best.as_ref().is_none_or(|(best_score, _)| score > *best_score) {
                    best = Some((score, dm));
                }
            }
        }
        best.map(|(_, dm)| dm)
    }

    fn status_message(status: DISP_CHANGE) -> &'static str {
        if status == DISP_CHANGE_SUCCESSFUL {
            "success"
        } else if status == DISP_CHANGE_RESTART {
            "a reboot is required for this mode"
        } else if status == DISP_CHANGE_BADMODE {
            "this mode is not supported by the display"
        } else if status == DISP_CHANGE_NOTUPDATED {
            "the display mode could not be applied"
        } else if status == DISP_CHANGE_BADFLAGS {
            "invalid display mode flags"
        } else if status == DISP_CHANGE_BADPARAM {
            "invalid display mode parameters"
        } else if status == DISP_CHANGE_BADDUALVIEW {
            "the display does not support this mode"
        } else if status == DISP_CHANGE_FAILED {
            "the display driver rejected this mode"
        } else {
            "unknown display mode error"
        }
    }

    pub fn query(window: &Window) -> DisplayInfo {
        let device = device_for_window(window).or_else(primary_device);
        let Some(device) = device else {
            return DisplayInfo {
                current: None,
                modes: fallback_modes(),
            };
        };
        let current = current_devmode(&device).map(|dm| mode_from_devmode(&dm));
        let modes = enumerate_modes(&device);
        DisplayInfo {
            current,
            modes: if modes.is_empty() {
                fallback_modes()
            } else {
                modes
            },
        }
    }

    pub fn apply_mode(
        window: &Window,
        width: u32,
        height: u32,
        refresh_hz: u32,
    ) -> Result<(), String> {
        if width == 0 || height == 0 {
            return Ok(());
        }
        let device = device_for_window(window)
            .or_else(primary_device)
            .ok_or_else(|| "No active display found".to_string())?;
        let current_dm = current_devmode(&device);
        let current_hz = current_dm
            .as_ref()
            .map(mode_from_devmode)
            .map(|m| m.refresh_hz)
            .unwrap_or(0);

        // Remember the original desktop mode once so leaving Full Screen (or
        // closing the app) restores the user's desktop untouched.
        if let Some(current_dm) = current_dm {
            let mut saved = SAVED_MODE.lock().unwrap_or_else(|e| e.into_inner());
            if saved.is_none() {
                *saved = Some(SavedMode {
                    device,
                    mode: current_dm,
                });
            }
        }

        let Some(target) = find_target_devmode(&device, width, height, refresh_hz, current_hz)
        else {
            return Err(format!(
                "{}×{}{} is not supported by this display",
                width,
                height,
                if refresh_hz > 0 {
                    format!(" @ {refresh_hz} Hz")
                } else {
                    String::new()
                }
            ));
        };
        let dev_name = PCWSTR(device.as_ptr());
        let test = unsafe {
            ChangeDisplaySettingsExW(dev_name, Some(&target), None, CDS_TEST, None)
        };
        if test != DISP_CHANGE_SUCCESSFUL {
            return Err(format!(
                "Cannot use {}×{}: {}",
                width,
                height,
                status_message(test)
            ));
        }
        let status = unsafe {
            ChangeDisplaySettingsExW(dev_name, Some(&target), None, CDS_FULLSCREEN, None)
        };
        if status == DISP_CHANGE_SUCCESSFUL {
            Ok(())
        } else {
            Err(format!(
                "Could not switch to {}×{}: {}",
                width,
                height,
                status_message(status)
            ))
        }
    }

    pub fn restore_temporary_mode() -> bool {
        let saved = SAVED_MODE.lock().unwrap_or_else(|e| e.into_inner()).take();
        let Some(saved) = saved else {
            return false;
        };
        let dev_name = PCWSTR(saved.device.as_ptr());
        let status = unsafe {
            ChangeDisplaySettingsExW(dev_name, Some(&saved.mode), None, CDS_FULLSCREEN, None)
        };
        if status != DISP_CHANGE_SUCCESSFUL {
            // Fall back to the mode stored in the registry for this display.
            unsafe {
                ChangeDisplaySettingsExW(dev_name, None, None, CDS_TYPE(0), None);
            }
        }
        true
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::*;

    pub fn query(_window: &Window) -> DisplayInfo {
        DisplayInfo {
            current: None,
            modes: fallback_modes(),
        }
    }

    pub fn apply_mode(
        _window: &Window,
        _width: u32,
        _height: u32,
        _refresh_hz: u32,
    ) -> Result<(), String> {
        Err("Display mode switching is only supported on Windows".to_string())
    }

    pub fn restore_temporary_mode() -> bool {
        false
    }
}

pub fn query(window: &Window) -> DisplayInfo {
    platform::query(window)
}

pub fn apply_mode(
    window: &Window,
    width: u32,
    height: u32,
    refresh_hz: u32,
) -> Result<(), String> {
    platform::apply_mode(window, width, height, refresh_hz)
}

/// Restore the desktop display mode saved before a Full Screen switch.
/// Returns true when a temporary mode had been active.
pub fn restore_temporary_mode() -> bool {
    platform::restore_temporary_mode()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_info_resolution_and_refresh_options() {
        let info = DisplayInfo {
            current: Some(DisplayMode {
                width: 2560,
                height: 1440,
                refresh_hz: 144,
            }),
            modes: vec![
                DisplayMode {
                    width: 1920,
                    height: 1080,
                    refresh_hz: 60,
                },
                DisplayMode {
                    width: 1920,
                    height: 1080,
                    refresh_hz: 144,
                },
                DisplayMode {
                    width: 2560,
                    height: 1440,
                    refresh_hz: 144,
                },
                DisplayMode {
                    width: 800,
                    height: 600,
                    refresh_hz: 60,
                },
            ],
        };
        assert_eq!(
            info.resolution_options(),
            vec![(1920, 1080), (2560, 1440)]
        );
        assert_eq!(info.refresh_rates(1920, 1080), vec![60, 144]);
        assert_eq!(info.refresh_rates(0, 0), vec![144]);
        assert!(info.supports_refresh(1920, 1080, 144));
        assert!(!info.supports_refresh(1920, 1080, 75));
        assert!(info.supports_refresh(1920, 1080, 0));
    }

    #[test]
    fn display_mode_label_formats_refresh() {
        assert_eq!(
            DisplayMode {
                width: 1920,
                height: 1080,
                refresh_hz: 60
            }
            .label(),
            "1920×1080 @ 60 Hz"
        );
        assert_eq!(
            DisplayMode {
                width: 1280,
                height: 720,
                refresh_hz: 0
            }
            .label(),
            "1280×720"
        );
    }
}
