//! Connected monitors, measured in physical pixels of the virtual screen.
//!
//! Windows only reports physical pixels to processes that are per-monitor DPI aware.
//! Tauri switches that on before the first window exists.

use serde::{Deserialize, Serialize};

/// A rectangle in physical pixels. The origin is the top left corner of the primary monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    /// First column to the right of the rectangle.
    pub fn right(&self) -> i32 {
        self.x.saturating_add(self.w)
    }

    /// First row below the rectangle.
    pub fn bottom(&self) -> i32 {
        self.y.saturating_add(self.h)
    }

    pub fn is_empty(&self) -> bool {
        self.w <= 0 || self.h <= 0
    }

    /// True when `other` lies completely inside of this rectangle.
    pub fn contains(&self, other: &Rect) -> bool {
        self.x <= other.x && self.y <= other.y && self.right() >= other.right() && self.bottom() >= other.bottom()
    }
}

#[cfg(windows)]
impl From<windows::Win32::Foundation::RECT> for Rect {
    fn from(r: windows::Win32::Foundation::RECT) -> Self {
        Self::new(r.left, r.top, r.right.saturating_sub(r.left), r.bottom.saturating_sub(r.top))
    }
}

#[cfg(windows)]
impl From<Rect> for windows::Win32::Foundation::RECT {
    fn from(r: Rect) -> Self {
        Self {
            left: r.x,
            top: r.y,
            right: r.right(),
            bottom: r.bottom(),
        }
    }
}

/// One monitor. Mirrors `MonitorInfo` in `ui/src/lib/types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    /// Position in [`list`]. The primary monitor is always 0.
    pub index: u32,
    /// Model name such as `DELL U2720Q`, or `DISPLAY1` when the monitor does not tell.
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// 1.0 at 96 dpi, 1.5 at 144 dpi.
    pub scale: f64,
    pub primary: bool,
    pub work_x: i32,
    pub work_y: i32,
    pub work_width: i32,
    pub work_height: i32,
}

impl Monitor {
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    /// The part that is not reserved by the taskbar and other app bars.
    pub fn work_area(&self) -> Rect {
        Rect::new(self.work_x, self.work_y, self.work_width, self.work_height)
    }
}

/// All monitors, the primary one first, the others from left to right.
pub fn list() -> Vec<Monitor> {
    let mut monitors = imp::monitors();
    sort_and_number(&mut monitors);
    monitors
}

/// Windows enumerates monitors in no particular order. A fixed order keeps widgets and
/// wallpapers on the same monitor after a restart.
fn sort_and_number(monitors: &mut [Monitor]) {
    monitors.sort_by_key(|m| (!m.primary, m.x, m.y));
    for (index, monitor) in (0u32..).zip(monitors.iter_mut()) {
        monitor.index = index;
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn monitors() -> Vec<super::Monitor> {
        Vec::new()
    }
}

#[cfg(windows)]
mod imp {
    use super::{Monitor, Rect};
    use std::collections::HashMap;
    use windows::core::BOOL;
    use windows::Win32::Devices::Display::{
        DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
        DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_DEVICE_INFO_TYPE,
        DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME,
        QDC_ONLY_ACTIVE_PATHS,
    };
    use windows::Win32::Foundation::{ERROR_SUCCESS, LPARAM, LUID, RECT};
    use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW};
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    use windows::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

    pub fn monitors() -> Vec<Monitor> {
        let names = model_names();
        handles().into_iter().filter_map(|handle| describe(handle, &names)).collect()
    }

    fn handles() -> Vec<HMONITOR> {
        unsafe extern "system" fn push(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
            // SAFETY: `list` points to the vector below, which outlives the enumeration.
            unsafe { (*(list.0 as *mut Vec<HMONITOR>)).push(monitor) };
            true.into()
        }
        let mut list: Vec<HMONITOR> = Vec::new();
        // SAFETY: the callback only runs during this call and gets a valid pointer to `list`.
        let _ = unsafe { EnumDisplayMonitors(None, None, Some(push), LPARAM(&raw mut list as isize)) };
        list
    }

    /// `None` when the monitor was unplugged in the meantime.
    fn describe(handle: HMONITOR, names: &HashMap<String, String>) -> Option<Monitor> {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        // SAFETY: the pointer refers to a MONITORINFOEXW, which `cbSize` announces.
        if !unsafe { GetMonitorInfoW(handle, (&raw mut info).cast()) }.as_bool() {
            return None;
        }
        let bounds = Rect::from(info.monitorInfo.rcMonitor);
        let work = Rect::from(info.monitorInfo.rcWork);
        let device = text(&info.szDevice);
        let name = names
            .get(&device)
            .cloned()
            .unwrap_or_else(|| device.trim_start_matches(r"\\.\").to_string());
        (!bounds.is_empty()).then(|| Monitor {
            index: 0,
            name,
            x: bounds.x,
            y: bounds.y,
            width: bounds.w,
            height: bounds.h,
            scale: scale(handle),
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
            work_x: work.x,
            work_y: work.y,
            work_width: work.w,
            work_height: work.h,
        })
    }

    fn scale(handle: HMONITOR) -> f64 {
        let (mut x, mut y) = (0, 0);
        // SAFETY: both pointers are valid for the duration of the call.
        match unsafe { GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut x, &mut y) } {
            Ok(()) if x > 0 => f64::from(x) / 96.0,
            _ => 1.0,
        }
    }

    /// Maps device names such as `\\.\DISPLAY1` to the model name from the EDID.
    fn model_names() -> HashMap<String, String> {
        active_paths()
            .iter()
            .filter_map(|path| {
                let source = source_device(path.sourceInfo.adapterId, path.sourceInfo.id)?;
                let model = target_model(path.targetInfo.adapterId, path.targetInfo.id)?;
                (!model.is_empty()).then_some((source, model))
            })
            .collect()
    }

    fn active_paths() -> Vec<DISPLAYCONFIG_PATH_INFO> {
        let (mut path_count, mut mode_count) = (0, 0);
        // SAFETY: both pointers are valid for the duration of the call.
        if unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count) } != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
        // SAFETY: the counts are the lengths of the two buffers.
        let status = unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut path_count,
                paths.as_mut_ptr(),
                &mut mode_count,
                modes.as_mut_ptr(),
                None,
            )
        };
        paths.truncate(if status == ERROR_SUCCESS { path_count as usize } else { 0 });
        paths
    }

    fn source_device(adapter: LUID, id: u32) -> Option<String> {
        let mut name = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            header: header::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, adapter, id),
            ..Default::default()
        };
        // SAFETY: the header describes type and size of the whole structure.
        let status = unsafe { DisplayConfigGetDeviceInfo((&raw mut name).cast()) };
        (status == 0).then(|| text(&name.viewGdiDeviceName))
    }

    fn target_model(adapter: LUID, id: u32) -> Option<String> {
        let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME {
            header: header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, adapter, id),
            ..Default::default()
        };
        // SAFETY: the header describes type and size of the whole structure.
        let status = unsafe { DisplayConfigGetDeviceInfo((&raw mut name).cast()) };
        (status == 0).then(|| text(&name.monitorFriendlyDeviceName))
    }

    fn header<T>(kind: DISPLAYCONFIG_DEVICE_INFO_TYPE, adapter: LUID, id: u32) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
        DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: kind,
            size: size_of::<T>() as u32,
            adapterId: adapter,
            id,
        }
    }

    /// Text up to the first NUL.
    fn text(buffer: &[u16]) -> String {
        let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..end])
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A monitor with a 40 px taskbar at the bottom.
    pub(crate) fn monitor(bounds: Rect, primary: bool) -> Monitor {
        Monitor {
            index: 0,
            name: "Test".into(),
            x: bounds.x,
            y: bounds.y,
            width: bounds.w,
            height: bounds.h,
            scale: 1.0,
            primary,
            work_x: bounds.x,
            work_y: bounds.y,
            work_width: bounds.w,
            work_height: bounds.h - 40,
        }
    }

    #[test]
    fn primary_monitor_comes_first() {
        let mut monitors = [
            monitor(Rect::new(1920, 0, 1920, 1080), false),
            monitor(Rect::new(-1280, 0, 1280, 1024), false),
            monitor(Rect::new(0, 0, 1920, 1080), true),
        ];
        sort_and_number(&mut monitors);
        assert_eq!(monitors.each_ref().map(|m| (m.index, m.x)), [(0, 0), (1, -1280), (2, 1920)]);
    }

    #[test]
    fn rect_edges_do_not_overflow() {
        let rect = Rect::new(i32::MAX - 1, 0, i32::MAX, 10);
        assert_eq!(rect.right(), i32::MAX);
        assert!(!rect.is_empty());
        assert!(Rect::new(0, 0, 0, 5).is_empty());
        assert!(Rect::new(0, 0, 5, -1).is_empty());
    }

    #[test]
    fn contains_includes_equal_rects() {
        let outer = Rect::new(0, 0, 100, 100);
        assert!(outer.contains(&outer));
        assert!(!outer.contains(&Rect::new(1, 0, 100, 100)));
    }

    #[test]
    fn json_matches_the_ui_types() {
        let json = serde_json::to_value(monitor(Rect::new(0, 0, 800, 600), true)).unwrap();
        let mut keys: Vec<_> = json.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        let expected = [
            "height",
            "index",
            "name",
            "primary",
            "scale",
            "width",
            "workHeight",
            "workWidth",
            "workX",
            "workY",
            "x",
            "y",
        ];
        assert_eq!(keys, expected);
    }

    #[cfg(windows)]
    #[test]
    fn finds_the_primary_monitor() {
        let monitors = list();
        let primary = monitors.first().expect("the test needs a desktop");
        assert!(primary.primary);
        assert_eq!((primary.index, primary.x, primary.y), (0, 0, 0));
        assert!(primary.width >= 640 && primary.height >= 480);
        assert!(primary.scale >= 1.0);
        assert!(!primary.name.is_empty() && !primary.name.contains('\\'));
        assert!(primary.bounds().contains(&primary.work_area()));
        assert_eq!(monitors.iter().filter(|m| m.primary).count(), 1);
    }
}
