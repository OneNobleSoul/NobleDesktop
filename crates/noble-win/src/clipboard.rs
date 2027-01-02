//! Watches the clipboard for the history and writes entries back.
//!
//! What we write ourselves carries a marker format, so the listener does not report it again.
//! Content that password managers flag as private is never read, except when the user inserts it with
//! [`current_text`].

use crate::{Result, WinError};
use std::io::Cursor;
use std::path::PathBuf;

/// Larger texts are ignored. Cutting them would leave a useless entry in the history.
#[cfg(any(windows, test))]
const MAX_TEXT_BYTES: usize = 4 * 1024 * 1024;
/// Enough for a screenshot of an 8K monitor.
const MAX_PIXELS: u64 = 40_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipContent {
    Text(String),
    /// Absolute paths in the order Windows gave them.
    Files(Vec<String>),
    Image {
        png: Vec<u8>,
        width: u32,
        height: u32,
    },
}

/// Something another app copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipEvent {
    pub content: ClipContent,
    /// File name of the program, for example `notepad.exe`. Empty when it is unknown.
    pub source_app: String,
}

/// Stops the listener when it is dropped, and waits for a callback that is still running.
#[derive(Debug)]
pub struct ListenerHandle {
    #[cfg(windows)]
    _thread: imp::ListenerThread,
}

/// Calls `callback` whenever another app copied text, files or an image. The callback runs on
/// a thread of its own. Further changes wait until it returns.
pub fn spawn_listener(callback: impl FnMut(ClipEvent) + Send + 'static) -> Result<ListenerHandle> {
    imp::spawn_listener(callback)
}

pub fn write_text(text: &str) -> Result<()> {
    imp::write_text(text)
}

/// The text that is in the clipboard now, and whether its program marked it as private. Our own counts too.
pub fn current_text() -> Result<Option<(String, bool)>> {
    imp::current_text()
}

/// A number that is another one as soon as somebody copies something.
pub fn sequence() -> u32 {
    imp::sequence()
}

/// Copies a password. Neither our history nor the one of Windows or its cloud keeps it.
pub fn write_secret(text: &str) -> Result<()> {
    imp::write_secret(text)
}

/// Copies files like Explorer does, so they can be pasted into folders and mails.
/// All paths have to be absolute and exist.
pub fn write_files(paths: &[PathBuf]) -> Result<()> {
    if paths.is_empty() {
        return Err(WinError::Invalid("there is no file to copy".into()));
    }
    match paths.iter().find(|path| !path.is_absolute() || !path.exists()) {
        Some(missing) => Err(WinError::Invalid(format!("{} does not exist", missing.display()))),
        None => imp::write_files(paths),
    }
}

/// Copies an image as PNG and as bitmap for apps that do not understand PNG.
pub fn write_png(png: &[u8]) -> Result<()> {
    imp::write_png(png, &decode_png(png)?, false)
}

/// Like [`write_png`], for a picture that no history keeps, see [`write_secret`].
pub fn write_private_png(png: &[u8]) -> Result<()> {
    imp::write_png(png, &decode_png(png)?, true)
}

/// Straight RGBA pixels, rows from top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[cfg(any(windows, test))]
pub(crate) fn encode_png(image: &Image) -> Result<Vec<u8>> {
    let invalid = |e: png::EncodingError| WinError::Invalid(format!("the image cannot be stored: {e}"));
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    // Screenshots are large, and speed matters more here than the last kilobytes.
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(invalid)?;
    writer.write_image_data(&image.rgba).map_err(invalid)?;
    writer.finish().map_err(invalid)?;
    Ok(bytes)
}

pub(crate) fn decode_png(bytes: &[u8]) -> Result<Image> {
    let invalid = |e: png::DecodingError| WinError::Invalid(format!("this is not a valid PNG image: {e}"));
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(invalid)?;
    let (width, height) = (reader.info().width, reader.info().height);
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(WinError::Invalid("the image is too large".into()));
    }
    let mut pixels = vec![0; reader.output_buffer_size().unwrap_or(0)];
    let frame = reader.next_frame(&mut pixels).map_err(invalid)?;
    pixels.truncate(frame.buffer_size());
    let rgba = match frame.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::GrayscaleAlpha => pixels
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|[gray, alpha]| [*gray, *gray, *gray, *alpha])
            .collect(),
        other => return Err(WinError::Invalid(format!("unsupported PNG colour type {other:?}"))),
    };
    Ok(Image { width, height, rgba })
}

/// Size of a PNG image and the length of its data. Clipboard memory is often larger than its
/// content, and browsers complain about bytes after the end.
#[cfg(any(windows, test))]
fn measure_png(bytes: &[u8]) -> Option<(u32, u32, usize)> {
    let number = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || bytes.get(12..16)? != b"IHDR" {
        return None;
    }
    let (width, height) = (number(16)?, number(20)?);
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let mut chunk = 8;
    loop {
        // Every chunk has a length, a name, the data and a checksum.
        let end = chunk + 12 + number(chunk)? as usize;
        let name = bytes.get(chunk + 4..chunk + 8)?;
        if end > bytes.len() {
            return None;
        }
        if name == b"IEND" {
            return Some((width, height, end));
        }
        chunk = end;
    }
}

/// Decodes a packed device independent bitmap (`CF_DIB`, `CF_DIBV5`). `None` for broken data
/// and for the run length encoded and embedded formats nobody puts on the clipboard.
#[cfg(any(windows, test))]
fn decode_dib(bytes: &[u8]) -> Option<Image> {
    const RGB: u32 = 0;
    const BITFIELDS: u32 = 3;
    const ALPHA_BITFIELDS: u32 = 6;
    let u32_at = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?));

    let header = u32_at(0)? as usize;
    let (width, height) = (u32_at(4)? as i32, u32_at(8)? as i32);
    let depth = u32_at(12)? >> 16;
    let compression = u32_at(16)?;
    let colors_used = u32_at(32)? as usize;
    let rows = height.unsigned_abs();
    if !(40..=1024).contains(&header) || width <= 0 || rows == 0 || i64::from(width) * i64::from(rows) > MAX_PIXELS as i64 {
        return None;
    }

    let mut pixels_at = header;
    let masks = match (compression, depth) {
        (RGB, 1 | 4 | 8) => [0; 4],
        (RGB, 16) => [0x7C00, 0x03E0, 0x001F, 0],
        (RGB, 24 | 32) => [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0],
        (BITFIELDS | ALPHA_BITFIELDS, 16 | 32) => {
            // The masks sit at the same place, no matter if they are part of the header.
            let has_alpha = header >= 56 || compression == ALPHA_BITFIELDS;
            let masks = [u32_at(40)?, u32_at(44)?, u32_at(48)?, if has_alpha { u32_at(52)? } else { 0 }];
            if header == 40 {
                pixels_at += if has_alpha { 16 } else { 12 };
            } else if (0..3).all(|i| u32_at(header + i * 4) == Some(masks[i])) {
                // Some apps write the masks a second time behind the larger headers.
                pixels_at += 12;
            }
            masks
        }
        _ => return None,
    };
    let palette_len = if depth <= 8 && colors_used == 0 { 1 << depth } else { colors_used };
    let palette = bytes.get(pixels_at..pixels_at.checked_add(palette_len.checked_mul(4)?)?)?;
    pixels_at += palette.len();

    let stride = (width as usize * depth as usize).div_ceil(32) * 4;
    let pixels = bytes.get(pixels_at..pixels_at.checked_add(stride * rows as usize)?)?;
    let mut rgba = Vec::with_capacity(width as usize * rows as usize * 4);
    for row in 0..rows as usize {
        // A positive height means that the last row comes first.
        let line = if height > 0 { rows as usize - 1 - row } else { row };
        let line = &pixels[line * stride..][..stride];
        for x in 0..width as usize {
            rgba.extend(match depth {
                32 => from_masks(
                    u32::from_le_bytes([line[x * 4], line[x * 4 + 1], line[x * 4 + 2], line[x * 4 + 3]]),
                    masks,
                ),
                24 => [line[x * 3 + 2], line[x * 3 + 1], line[x * 3], 255],
                16 => from_masks(u32::from(u16::from_le_bytes([line[x * 2], line[x * 2 + 1]])), masks),
                _ => {
                    let bits = depth as usize;
                    let shift = 8 - bits - (x * bits) % 8;
                    let index = usize::from(line[x * bits / 8] >> shift) & ((1 << bits) - 1);
                    let color = palette.get(index * 4..index * 4 + 3)?;
                    [color[2], color[1], color[0], 255]
                }
            });
        }
    }
    make_visible(&mut rgba);
    Some(Image {
        width: width as u32,
        height: rows,
        rgba,
    })
}

#[cfg(any(windows, test))]
fn from_masks(pixel: u32, [red, green, blue, alpha]: [u32; 4]) -> [u8; 4] {
    let channel = |mask: u32| {
        let shift = mask.trailing_zeros() % 32;
        let max = u64::from(mask >> shift).max(1);
        (u64::from((pixel & mask) >> shift) * 255 / max) as u8
    };
    [
        channel(red),
        channel(green),
        channel(blue),
        if alpha == 0 { 255 } else { channel(alpha) },
    ]
}

/// Many programs announce an alpha channel and leave it at zero. An invisible image makes no
/// sense, so it counts as opaque.
#[cfg(any(windows, test))]
pub(crate) fn make_visible(rgba: &mut [u8]) {
    let pixels = rgba.as_chunks_mut::<4>().0;
    if pixels.iter().all(|pixel| pixel[3] == 0) {
        pixels.iter_mut().for_each(|pixel| pixel[3] = 255);
    }
}

/// `CF_DIBV5` with straight alpha, rows from bottom to top because some apps expect that.
#[cfg(any(windows, test))]
fn encode_dib(image: &Image) -> Vec<u8> {
    const HEADER: usize = 124;
    const SRGB: u32 = 0x7352_4742;
    let mut dib = vec![0; HEADER];
    let mut put = |at: usize, value: u32| dib[at..at + 4].copy_from_slice(&value.to_le_bytes());
    put(0, HEADER as u32);
    put(4, image.width);
    put(8, image.height);
    put(12, 1 | 32 << 16);
    put(16, 3);
    put(20, image.rgba.len() as u32);
    put(40, 0x00FF_0000);
    put(44, 0x0000_FF00);
    put(48, 0x0000_00FF);
    put(52, 0xFF00_0000);
    put(56, SRGB);
    dib.reserve(image.rgba.len());
    for row in image.rgba.chunks_exact(image.width as usize * 4).rev() {
        dib.extend(row.as_chunks::<4>().0.iter().flat_map(|[r, g, b, a]| [*b, *g, *r, *a]));
    }
    dib
}

/// NUL terminated UTF-16 as bytes. A NUL inside of the text would cut it off for other apps.
#[cfg(any(windows, test))]
fn encode_text(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .filter(|c| *c != 0)
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Text up to the first NUL. `None` when it is empty or too large.
#[cfg(any(windows, test))]
fn decode_text(bytes: &[u8]) -> Option<String> {
    let units = bytes.as_chunks::<2>().0.iter().map(|unit| u16::from_le_bytes(*unit));
    let units: Vec<u16> = units.take(MAX_TEXT_BYTES / 2 + 1).take_while(|unit| *unit != 0).collect();
    (!units.is_empty() && units.len() * 2 <= MAX_TEXT_BYTES).then(|| String::from_utf16_lossy(&units))
}

#[cfg(not(windows))]
mod imp {
    use super::{ClipEvent, Image, ListenerHandle, Result};
    use crate::WinError;
    use std::path::PathBuf;

    pub fn spawn_listener(_: impl FnMut(ClipEvent) + Send + 'static) -> Result<ListenerHandle> {
        Err(WinError::Unsupported)
    }

    pub fn write_text(_: &str) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn write_secret(_: &str) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn write_files(_: &[PathBuf]) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn write_png(_: &[u8], _: &Image, _: bool) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn current_text() -> Result<Option<(String, bool)>> {
        Err(WinError::Unsupported)
    }

    pub fn sequence() -> u32 {
        0
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::appwindows::{foreground, process_id, process_name};
    use std::os::windows::ffi::OsStrExt;
    use std::sync::mpsc;
    use std::thread::{sleep, JoinHandle};
    use std::time::Duration;
    use windows::core::{w, Error, PCWSTR};
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND, LPARAM, POINT, WPARAM};
    use windows::Win32::System::DataExchange::{
        AddClipboardFormatListener, CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardOwner, GetClipboardSequenceNumber,
        IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, RemoveClipboardFormatListener, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::{CF_DIB, CF_DIBV5, CF_HDROP, CF_UNICODETEXT};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Shell::{DragQueryFileW, DROPFILES, HDROP};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, DispatchMessageW, GetMessageW, KillTimer, PostThreadMessageW, SetTimer, HWND_MESSAGE, MSG,
        WINDOW_EX_STYLE, WM_CLIPBOARDUPDATE, WM_QUIT, WM_TIMER, WS_POPUP,
    };

    const MAX_FILES: u32 = 1000;
    /// How often the listener comes back to a clipboard that another program keeps open, about ten seconds together.
    const RETRIES: u32 = 12;
    /// Pause in between, in milliseconds.
    const RETRY_PAUSE: u32 = 300;
    const RETRY_TIMER: usize = 1;
    /// Marks everything we write.
    const OWN: PCWSTR = w!("NobleDesktop.OwnClip");
    const PNG: PCWSTR = w!("PNG");
    const DROP_EFFECT: PCWSTR = w!("Preferred DropEffect");
    /// Set by password managers. Their presence alone means "do not record this".
    const PRIVATE: [PCWSTR; 2] = [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("Clipboard Viewer Ignore")];
    /// Holds a number, 0 means "do not record this".
    const ALLOW_HISTORY: PCWSTR = w!("CanIncludeInClipboardHistory");
    const ALLOW_CLOUD: PCWSTR = w!("CanUploadToCloudClipboard");

    #[derive(Debug)]
    pub struct ListenerThread {
        id: u32,
        thread: Option<JoinHandle<()>>,
    }

    impl Drop for ListenerThread {
        fn drop(&mut self) {
            // SAFETY: the message carries no pointers. The id stays valid while we hold the handle.
            let _ = unsafe { PostThreadMessageW(self.id, WM_QUIT, WPARAM(0), LPARAM(0)) };
            let Some(thread) = self.thread.take() else { return };
            // A callback that drops the handle would otherwise wait for itself.
            if thread.thread().id() != std::thread::current().id() {
                let _ = thread.join();
            }
        }
    }

    pub fn spawn_listener(mut callback: impl FnMut(ClipEvent) + Send + 'static) -> Result<ListenerHandle> {
        let (ready, started) = mpsc::channel();
        let thread = std::thread::Builder::new().name("clipboard".into()).spawn(move || {
            let listener = match ListenerWindow::new() {
                Ok(listener) => listener,
                Err(e) => return drop(ready.send(Err(e))),
            };
            // SAFETY: takes no arguments.
            let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
            listener.run(&mut callback);
        })?;
        let id = started
            .recv()
            .map_err(|_| WinError::Invalid("the clipboard listener did not start".into()))??;
        Ok(ListenerHandle {
            _thread: ListenerThread { id, thread: Some(thread) },
        })
    }

    /// Invisible window that only receives messages. Windows ties clipboard access to a window.
    struct MessageWindow(HWND);

    impl MessageWindow {
        fn new() -> Result<Self> {
            // SAFETY: `STATIC` is a class of Windows itself, no pointers are passed on.
            let window = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("STATIC"),
                    None,
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    Some(HWND_MESSAGE),
                    None,
                    None,
                    None,
                )
            };
            window.map(Self).map_err(WinError::api("CreateWindowExW"))
        }
    }

    impl Drop for MessageWindow {
        fn drop(&mut self) {
            // SAFETY: we created the window on this thread and nobody else destroys it.
            let _ = unsafe { DestroyWindow(self.0) };
        }
    }

    struct ListenerWindow(MessageWindow);

    impl ListenerWindow {
        fn new() -> Result<Self> {
            let window = MessageWindow::new()?;
            // SAFETY: the window belongs to this thread and lives as long as the registration.
            unsafe { AddClipboardFormatListener(window.0) }.map_err(WinError::api("AddClipboardFormatListener"))?;
            Ok(Self(window))
        }

        /// Runs until the thread receives `WM_QUIT`.
        fn run(&self, callback: &mut impl FnMut(ClipEvent)) {
            let mut seen = 0;
            let (mut retries, mut source) = (0, String::new());
            let mut message = MSG::default();
            // SAFETY: the pointer is valid for the duration of the call. -1 reports an error.
            while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
                match message.message {
                    WM_CLIPBOARDUPDATE => {
                        retries = RETRIES;
                        // At once, because small tools end right after they have copied.
                        source = owner().or_else(|| foreground().map(|f| f.process)).unwrap_or_default();
                    }
                    WM_TIMER => retries = retries.saturating_sub(1),
                    _ => {
                        // SAFETY: the message comes straight from the queue.
                        unsafe { DispatchMessageW(&message) };
                        continue;
                    }
                }
                // SAFETY: the window belongs to this thread. Without a timer the call does nothing.
                let _ = unsafe { KillTimer(Some(self.0 .0), RETRY_TIMER) };
                let version = sequence();
                // Programs that write several formats one by one cause a message for each.
                if version == seen && version != 0 {
                    continue;
                }
                match read(self.0 .0, &source) {
                    // Another program still has it open. Giving up here would lose the copy.
                    Err(_) if retries > 0 => {
                        // SAFETY: as above, and there is no function to call.
                        unsafe { SetTimer(Some(self.0 .0), RETRY_TIMER, RETRY_PAUSE, None) };
                    }
                    found => {
                        seen = version;
                        if let Ok(Some(event)) = found {
                            callback(event);
                        }
                    }
                }
            }
        }
    }

    impl Drop for ListenerWindow {
        fn drop(&mut self) {
            // SAFETY: the window still exists, it is destroyed after this.
            let _ = unsafe { RemoveClipboardFormatListener(self.0 .0) };
        }
    }

    /// The program that owns the clipboard. `None` when it copied without a window.
    fn owner() -> Option<String> {
        // SAFETY: takes no arguments.
        let window = unsafe { GetClipboardOwner() }.ok()?;
        process_name(process_id(window))
    }

    /// Access to the clipboard. Only one program can have it at a time.
    struct Clipboard;

    impl Clipboard {
        /// Tries for about half a second, because other clipboard tools read at the same moment.
        fn open(window: HWND) -> Result<Self> {
            let mut attempt = 0;
            loop {
                // SAFETY: the window belongs to this thread.
                match unsafe { OpenClipboard(Some(window)) } {
                    Ok(()) => return Ok(Self),
                    Err(e) if attempt == 20 => return Err(WinError::api("OpenClipboard")(e)),
                    Err(_) => sleep(Duration::from_millis(25)),
                }
                attempt += 1;
            }
        }

        fn has(&self, format: u32) -> bool {
            // SAFETY: takes a plain number.
            unsafe { IsClipboardFormatAvailable(format) }.is_ok()
        }

        /// A copy of the data, `None` when the format is missing or larger than `limit`.
        fn bytes(&self, format: u32, limit: usize) -> Option<Vec<u8>> {
            // SAFETY: the clipboard is open. The memory belongs to it and stays valid until it closes.
            let memory = HGLOBAL(unsafe { GetClipboardData(format) }.ok()?.0);
            // SAFETY: as above.
            let size = unsafe { GlobalSize(memory) };
            if size > limit {
                return None;
            }
            // SAFETY: as above.
            let data = unsafe { GlobalLock(memory) }.cast::<u8>();
            if data.is_null() {
                return None;
            }
            // SAFETY: the locked block has `size` readable bytes.
            let bytes = unsafe { std::slice::from_raw_parts(data, size) }.to_vec();
            // SAFETY: matches the lock above. The result reports the remaining locks, not a failure.
            let _ = unsafe { GlobalUnlock(memory) };
            Some(bytes)
        }

        fn put(&self, format: u32, bytes: &[u8]) -> Result<()> {
            // SAFETY: allocates movable memory, which the clipboard asks for.
            let memory = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len()) }.map_err(WinError::api("GlobalAlloc"))?;
            // SAFETY: the block was just allocated.
            let target = unsafe { GlobalLock(memory) }.cast::<u8>();
            let copied = !target.is_null();
            if copied {
                // SAFETY: the block has room for `bytes` and does not overlap with it.
                unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), target, bytes.len()) };
                // SAFETY: matches the lock above.
                let _ = unsafe { GlobalUnlock(memory) };
            }
            // SAFETY: the clipboard is open and takes over the memory when this succeeds.
            let stored = if copied {
                unsafe { SetClipboardData(format, Some(HANDLE(memory.0))) }
            } else {
                Err(Error::from_thread())
            };
            if let Err(e) = stored {
                // SAFETY: the memory still belongs to us.
                let _ = unsafe { GlobalFree(Some(memory)) };
                return Err(WinError::api("SetClipboardData")(e));
            }
            Ok(())
        }
    }

    impl Drop for Clipboard {
        fn drop(&mut self) {
            // SAFETY: `open` succeeded on this thread.
            let _ = unsafe { CloseClipboard() };
        }
    }

    fn format(name: PCWSTR) -> u32 {
        // SAFETY: only called with the static names above. Repeated calls return the same number.
        unsafe { RegisterClipboardFormatW(name) }
    }

    /// What another app copied, `None` when there is nothing for the history. `source` counts when the clipboard
    /// has no owner any more. An error means that it is still in use.
    fn read(window: HWND, source: &str) -> Result<Option<ClipEvent>> {
        let Some(clipboard) = open_for_reading(window)? else {
            return Ok(None);
        };
        // Another program may have copied while we waited. Now nobody can, so this name belongs to the content.
        let source_app = owner().unwrap_or_else(|| source.to_owned());
        // Office offers a picture of copied text, so the picture comes last.
        let content = read_files(&clipboard).or_else(|| read_text(&clipboard));
        drop(clipboard);
        let content = match content {
            None => read_image(window)?,
            found => found,
        };
        Ok(content.map(|content| ClipEvent { content, source_app }))
    }

    /// `None` when the content is ours or marked as private.
    fn open_for_reading(window: HWND) -> Result<Option<Clipboard>> {
        let clipboard = Clipboard::open(window)?;
        Ok((!clipboard.has(format(OWN)) && !is_private(&clipboard)).then_some(clipboard))
    }

    fn is_private(clipboard: &Clipboard) -> bool {
        let history = format(ALLOW_HISTORY);
        // A flag that cannot be read is treated like a forbidding one.
        let forbidden = || clipboard.has(history) && clipboard.bytes(history, 4096).is_none_or(|b| b.iter().take(4).all(|b| *b == 0));
        PRIVATE.iter().any(|name| clipboard.has(format(*name))) || forbidden()
    }

    fn read_text(clipboard: &Clipboard) -> Option<ClipContent> {
        plain_text(clipboard).map(ClipContent::Text)
    }

    fn plain_text(clipboard: &Clipboard) -> Option<String> {
        decode_text(&clipboard.bytes(u32::from(CF_UNICODETEXT.0), 2 * MAX_TEXT_BYTES)?)
    }

    pub fn current_text() -> Result<Option<(String, bool)>> {
        let window = MessageWindow::new()?;
        let clipboard = Clipboard::open(window.0)?;
        Ok(plain_text(&clipboard).map(|text| (text, is_private(&clipboard))))
    }

    pub fn sequence() -> u32 {
        // SAFETY: takes no arguments.
        unsafe { GetClipboardSequenceNumber() }
    }

    fn read_files(clipboard: &Clipboard) -> Option<ClipContent> {
        if !clipboard.has(u32::from(CF_HDROP.0)) {
            return None;
        }
        // SAFETY: the clipboard is open and keeps the list valid until it closes.
        let list = HDROP(unsafe { GetClipboardData(u32::from(CF_HDROP.0)) }.ok()?.0);
        // SAFETY: this index asks for the number of files.
        let count = unsafe { DragQueryFileW(list, u32::MAX, None) }.min(MAX_FILES);
        let files: Vec<String> = (0..count).filter_map(|index| dropped_file(list, index)).collect();
        (!files.is_empty()).then_some(ClipContent::Files(files))
    }

    fn dropped_file(list: HDROP, index: u32) -> Option<String> {
        // SAFETY: without a buffer the function returns the length.
        let len = unsafe { DragQueryFileW(list, index, None) } as usize;
        let mut path = vec![0u16; len + 1];
        // SAFETY: the buffer has room for the path and its terminator.
        let copied = unsafe { DragQueryFileW(list, index, Some(&mut path)) } as usize;
        (copied > 0).then(|| String::from_utf16_lossy(&path[..copied]))
    }

    /// Only copies the picture while the clipboard is open. Decoding a big one takes a while, and
    /// no other program could paste in the meantime.
    fn read_image(window: HWND) -> Result<Option<ClipContent>> {
        let copy = |format: u32| -> Result<Option<Vec<u8>>> {
            let clipboard = open_for_reading(window)?;
            Ok(clipboard
                .filter(|c| c.has(format))
                .and_then(|c| c.bytes(format, 5 * MAX_PIXELS as usize)))
        };
        if let Some(mut png) = copy(format(PNG))? {
            if let Some((width, height, len)) = measure_png(&png) {
                png.truncate(len);
                return Ok(Some(ClipContent::Image { png, width, height }));
            }
        }
        // Windows converts between all bitmap formats, but the original has the better alpha channel.
        for format in [CF_DIBV5, CF_DIB] {
            let Some(image) = copy(u32::from(format.0))?.and_then(|bytes| decode_dib(&bytes)) else {
                continue;
            };
            let (width, height) = (image.width, image.height);
            return Ok(encode_png(&image).ok().map(|png| ClipContent::Image { png, width, height }));
        }
        Ok(None)
    }

    pub fn write_text(text: &str) -> Result<()> {
        write(&[(u32::from(CF_UNICODETEXT.0), &encode_text(text))])
    }

    pub fn write_secret(text: &str) -> Result<()> {
        write_private(&[(u32::from(CF_UNICODETEXT.0), &encode_text(text))])
    }

    pub fn write_files(paths: &[PathBuf]) -> Result<()> {
        const COPY: [u8; 4] = 1u32.to_le_bytes();
        write(&[(u32::from(CF_HDROP.0), &file_list(paths)), (format(DROP_EFFECT), &COPY)])
    }

    pub fn write_png(png: &[u8], image: &Image, is_private: bool) -> Result<()> {
        let write = if is_private { write_private } else { write };
        write(&[(format(PNG), png), (u32::from(CF_DIBV5.0), &encode_dib(image))])
    }

    fn write_private(formats: &[(u32, &[u8])]) -> Result<()> {
        const NO: &[u8] = &[0; 4];
        let flags = [PRIVATE[0], ALLOW_HISTORY, ALLOW_CLOUD].map(|flag| (format(flag), NO));
        write(&[&flags, formats].concat())
    }

    fn write(formats: &[(u32, &[u8])]) -> Result<()> {
        // Without a window of its own `EmptyClipboard` leaves the clipboard without an owner,
        // and `SetClipboardData` fails then.
        let owner = MessageWindow::new()?;
        let clipboard = Clipboard::open(owner.0)?;
        // SAFETY: the clipboard is open.
        unsafe { EmptyClipboard() }.map_err(WinError::api("EmptyClipboard"))?;
        clipboard.put(format(OWN), &[1])?;
        formats.iter().try_for_each(|(format, bytes)| clipboard.put(*format, bytes))
    }

    /// A `DROPFILES` header followed by the paths, each with a NUL, and one more NUL at the end.
    fn file_list(paths: &[PathBuf]) -> Vec<u8> {
        let header = DROPFILES {
            pFiles: size_of::<DROPFILES>() as u32,
            pt: POINT::default(),
            fNC: false.into(),
            fWide: true.into(),
        };
        // SAFETY: the structure is packed and holds plain numbers, so all its bytes are initialised.
        let header = unsafe { std::slice::from_raw_parts((&raw const header).cast::<u8>(), size_of::<DROPFILES>()) };
        let names = paths.iter().flat_map(|path| path.as_os_str().encode_wide().chain([0]));
        header.iter().copied().chain(names.chain([0]).flat_map(u16::to_le_bytes)).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::super::tests::sample;
        use super::*;
        use crate::appwindows::testing::{desktop_lock, wait_until};
        use std::sync::mpsc::Receiver;
        use std::sync::{Arc, Mutex};

        const TEXT: u32 = CF_UNICODETEXT.0 as u32;
        /// Longer than the listener tries.
        const PATIENCE: Duration = Duration::from_secs(20);

        /// Copies like any other program does, without our marker.
        fn foreign_copy(formats: &[(u32, &[u8])]) {
            let owner = MessageWindow::new().unwrap();
            let clipboard = Clipboard::open(owner.0).unwrap();
            // SAFETY: the clipboard is open.
            unsafe { EmptyClipboard() }.unwrap();
            formats.iter().for_each(|(format, bytes)| clipboard.put(*format, bytes).unwrap());
            drop(clipboard);
            // The owner has to live until the listener asked for it.
            sleep(Duration::from_millis(150));
        }

        fn listen() -> (ListenerHandle, Receiver<ClipEvent>) {
            let (sender, events) = mpsc::channel();
            let listener = spawn_listener(move |event| drop(sender.send(event))).unwrap();
            (listener, events)
        }

        fn next(events: &Receiver<ClipEvent>) -> Option<ClipContent> {
            events.recv_timeout(PATIENCE).ok().map(|e| e.content)
        }

        /// Copies a private text and a public one afterwards. Only the second may arrive.
        fn assert_ignored(events: &Receiver<ClipEvent>, write: impl FnOnce()) {
            write();
            sleep(Duration::from_millis(150));
            foreign_copy(&[(TEXT, &encode_text("public"))]);
            assert_eq!(next(events), Some(ClipContent::Text("public".into())));
        }

        fn with_open_clipboard<T>(read: impl FnOnce(&Clipboard) -> T) -> T {
            let window = MessageWindow::new().unwrap();
            let clipboard = Clipboard::open(window.0).unwrap();
            read(&clipboard)
        }

        #[test]
        fn text_of_another_program_arrives_with_its_name() {
            let _desktop = desktop_lock();
            let (_listener, events) = listen();
            foreign_copy(&[(TEXT, &encode_text("Grüße 👋"))]);
            let event = events.recv_timeout(PATIENCE).unwrap();
            assert_eq!(event.content, ClipContent::Text("Grüße 👋".into()));
            assert!(event.source_app.starts_with("noble_win"), "{}", event.source_app);
        }

        #[test]
        fn text_wins_over_a_picture_of_it() {
            let _desktop = desktop_lock();
            let (_listener, events) = listen();
            foreign_copy(&[(CF_DIBV5.0.into(), &encode_dib(&sample())), (TEXT, &encode_text("A1"))]);
            assert_eq!(next(&events), Some(ClipContent::Text("A1".into())));
        }

        #[test]
        fn files_arrive_as_paths() {
            let _desktop = desktop_lock();
            let (_listener, events) = listen();
            let paths = [PathBuf::from(r"C:\Größe.txt"), PathBuf::from(r"C:\windows")];
            foreign_copy(&[(CF_HDROP.0.into(), &file_list(&paths))]);
            assert_eq!(
                next(&events),
                Some(ClipContent::Files(vec![r"C:\Größe.txt".into(), r"C:\windows".into()]))
            );
        }

        #[test]
        fn images_arrive_as_png() {
            let _desktop = desktop_lock();
            let (_listener, events) = listen();
            foreign_copy(&[(CF_DIBV5.0.into(), &encode_dib(&sample()))]);
            let Some(ClipContent::Image { png, width: 2, height: 2 }) = next(&events) else {
                panic!()
            };
            assert_eq!(decode_png(&png).unwrap(), sample());

            let original = encode_png(&sample()).unwrap();
            foreign_copy(&[(CF_DIB.0.into(), &[0; 40]), (format(PNG), &original)]);
            assert_eq!(
                next(&events),
                Some(ClipContent::Image {
                    png: original,
                    width: 2,
                    height: 2
                })
            );
        }

        #[test]
        fn broken_png_falls_back_to_the_bitmap() {
            let _desktop = desktop_lock();
            let (_listener, events) = listen();
            foreign_copy(&[(format(PNG), b"not a png"), (CF_DIBV5.0.into(), &encode_dib(&sample()))]);
            assert!(matches!(next(&events), Some(ClipContent::Image { width: 2, height: 2, .. })));
        }

        #[test]
        fn private_content_is_ignored() {
            let _desktop = desktop_lock();
            let (_listener, events) = listen();
            let password = encode_text("hunter2");
            for flag in PRIVATE {
                assert_ignored(&events, || foreign_copy(&[(TEXT, &password), (format(flag), &[0])]));
            }
            assert_ignored(&events, || {
                foreign_copy(&[(TEXT, &password), (format(ALLOW_HISTORY), &0u32.to_le_bytes())])
            });
            foreign_copy(&[(TEXT, &encode_text("allowed")), (format(ALLOW_HISTORY), &1u32.to_le_bytes())]);
            assert_eq!(next(&events), Some(ClipContent::Text("allowed".into())));
        }

        #[test]
        fn own_writes_do_not_come_back() {
            let _desktop = desktop_lock();
            let (_listener, events) = listen();
            let png = encode_png(&sample()).unwrap();
            assert_ignored(&events, || write_text("own").unwrap());
            assert_ignored(&events, || write_secret("aB3$kL9!mQ2x").unwrap());
            assert_ignored(&events, || super::super::write_png(&png).unwrap());
            assert_ignored(&events, || super::super::write_private_png(&png).unwrap());
            assert_ignored(&events, || super::super::write_files(&[std::env::current_exe().unwrap()]).unwrap());
        }

        #[test]
        fn written_content_can_be_read_by_other_programs() {
            let _desktop = desktop_lock();
            write_text("Zeile 1\r\nZeile 2").unwrap();
            with_open_clipboard(|c| {
                assert_eq!(read_text(c), Some(ClipContent::Text("Zeile 1\r\nZeile 2".into())));
                assert!(!is_private(c));
            });

            write_secret("geheim").unwrap();
            with_open_clipboard(|c| {
                assert_eq!(read_text(c), Some(ClipContent::Text("geheim".into())), "it can still be pasted");
                assert!(is_private(c), "clipboard managers leave it alone");
            });

            let exe = std::env::current_exe().unwrap();
            super::super::write_files(std::slice::from_ref(&exe)).unwrap();
            with_open_clipboard(|c| {
                assert_eq!(read_files(c), Some(ClipContent::Files(vec![exe.to_string_lossy().into_owned()])));
                assert_eq!(read_text(c), None, "the previous content is gone");
            });

            let png = encode_png(&sample()).unwrap();
            super::super::write_png(&png).unwrap();
            with_open_clipboard(|c| {
                assert_eq!(c.bytes(format(PNG), usize::MAX), Some(png));
                let bitmap = c.bytes(CF_DIBV5.0.into(), usize::MAX).unwrap();
                assert_eq!(decode_dib(&bitmap), Some(sample()));
                assert!(!is_private(c));
            });
        }

        #[test]
        fn a_private_picture_can_be_pasted_but_is_not_kept() {
            let _desktop = desktop_lock();
            let png = encode_png(&sample()).unwrap();
            super::super::write_private_png(&png).unwrap();
            with_open_clipboard(|c| {
                assert_eq!(c.bytes(format(PNG), usize::MAX), Some(png));
                assert!(c.has(CF_DIBV5.0.into()));
                for flag in [PRIVATE[0], ALLOW_HISTORY, ALLOW_CLOUD, OWN] {
                    assert!(c.has(format(flag)));
                }
            });
        }

        #[test]
        fn the_current_text_says_whether_it_is_private() {
            let _desktop = desktop_lock();
            write_text("own").unwrap();
            assert_eq!(current_text().unwrap(), Some(("own".into(), false)));
            write_secret("geheim").unwrap();
            let version = sequence();
            assert_eq!(current_text().unwrap(), Some(("geheim".into(), true)));
            assert_eq!(sequence(), version, "reading changes nothing");
            write_text("other").unwrap();
            assert_ne!(sequence(), version);
            super::super::write_png(&encode_png(&sample()).unwrap()).unwrap();
            assert_eq!(current_text().unwrap(), None);
        }

        /// Holds the clipboard open until the returned sender is dropped.
        fn occupy() -> (mpsc::Sender<()>, JoinHandle<()>) {
            let (opened, is_open) = mpsc::channel();
            let (release, released) = mpsc::channel();
            let thread = std::thread::spawn(move || {
                with_open_clipboard(|_| {
                    opened.send(()).unwrap();
                    let _ = released.recv();
                });
            });
            is_open.recv().unwrap();
            (release, thread)
        }

        #[test]
        fn a_copy_arrives_after_another_program_kept_the_clipboard_open() {
            let _desktop = desktop_lock();
            let (sender, events) = mpsc::channel();
            let (go_on, may_go_on) = mpsc::channel::<()>();
            let _listener = spawn_listener(move |event| {
                let _ = sender.send(event);
                let _ = may_go_on.recv_timeout(PATIENCE);
            })
            .unwrap();
            foreign_copy(&[(TEXT, &encode_text("first"))]);
            assert_eq!(next(&events), Some(ClipContent::Text("first".into())));

            // The listener is still busy with the first text, so it finds the clipboard occupied for the second.
            foreign_copy(&[(TEXT, &encode_text("second"))]);
            let (release, blocker) = occupy();
            drop(go_on);
            sleep(Duration::from_millis(1500));
            drop(release);
            blocker.join().unwrap();
            assert_eq!(next(&events), Some(ClipContent::Text("second".into())));
        }

        #[test]
        fn waits_for_a_busy_clipboard() {
            let _desktop = desktop_lock();
            let (opened, is_open) = mpsc::channel();
            let blocker = std::thread::spawn(move || {
                with_open_clipboard(|_| {
                    opened.send(()).unwrap();
                    sleep(Duration::from_millis(200));
                });
            });
            is_open.recv().unwrap();
            write_text("patient").unwrap();
            blocker.join().unwrap();
            with_open_clipboard(|c| assert_eq!(read_text(c), Some(ClipContent::Text("patient".into()))));
        }

        #[test]
        fn dropping_the_handle_ends_the_thread() {
            let _desktop = desktop_lock();
            let alive = Arc::new(());
            let in_callback = alive.clone();
            let listener = spawn_listener(move |_| drop(in_callback.clone())).unwrap();
            assert_eq!(Arc::strong_count(&alive), 2);
            drop(listener);
            assert_eq!(Arc::strong_count(&alive), 1);
        }

        #[test]
        fn the_callback_may_stop_its_own_listener() {
            let _desktop = desktop_lock();
            let slot = Arc::new(Mutex::new(None));
            let (in_callback, alive) = (slot.clone(), Arc::downgrade(&slot));
            let listener = spawn_listener(move |_| drop(in_callback.lock().unwrap().take())).unwrap();
            *slot.lock().unwrap() = Some(listener);
            drop(slot);
            foreign_copy(&[(TEXT, &encode_text("stop"))]);
            assert!(wait_until(|| alive.strong_count() == 0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two by two pixels with different opacity.
    pub(super) fn sample() -> Image {
        let rgba = vec![255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 1, 9, 8, 7, 0];
        Image { width: 2, height: 2, rgba }
    }

    /// Header of 40 bytes for an uncompressed bitmap.
    fn dib(width: i32, height: i32, depth: u16, compression: u32, colors: u32, rest: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(40u32.to_le_bytes());
        bytes.extend(width.to_le_bytes());
        bytes.extend(height.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(depth.to_le_bytes());
        bytes.extend(compression.to_le_bytes());
        bytes.extend([0; 12]);
        bytes.extend(colors.to_le_bytes());
        bytes.extend([0; 4]);
        bytes.extend(rest);
        bytes
    }

    fn encode_with(color: png::ColorType, depth: png::BitDepth, data: &[u8], palette: Option<&[u8]>) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, 2, 1);
        encoder.set_color(color);
        encoder.set_depth(depth);
        if let Some(palette) = palette {
            encoder.set_palette(palette.to_vec());
        }
        encoder.write_header().unwrap().write_image_data(data).unwrap();
        bytes
    }

    #[test]
    fn png_round_trip_keeps_every_pixel() {
        assert_eq!(decode_png(&encode_png(&sample()).unwrap()).unwrap(), sample());
    }

    #[test]
    fn all_png_colour_types_become_rgba() {
        use png::{BitDepth, ColorType};
        let rgba = |bytes: Vec<u8>| decode_png(&bytes).unwrap().rgba;
        assert_eq!(
            rgba(encode_with(ColorType::Rgb, BitDepth::Eight, &[1, 2, 3, 4, 5, 6], None)),
            [1, 2, 3, 255, 4, 5, 6, 255]
        );
        assert_eq!(
            rgba(encode_with(ColorType::Grayscale, BitDepth::Eight, &[7, 9], None)),
            [7, 7, 7, 255, 9, 9, 9, 255]
        );
        assert_eq!(
            rgba(encode_with(ColorType::GrayscaleAlpha, BitDepth::Eight, &[7, 1, 9, 2], None)),
            [7, 7, 7, 1, 9, 9, 9, 2]
        );
        assert_eq!(
            rgba(encode_with(ColorType::Grayscale, BitDepth::Sixteen, &[7, 0, 9, 0], None)),
            [7, 7, 7, 255, 9, 9, 9, 255]
        );
        let palette = [10, 20, 30, 40, 50, 60];
        assert_eq!(
            rgba(encode_with(ColorType::Indexed, BitDepth::Eight, &[1, 0], Some(&palette))),
            [40, 50, 60, 255, 10, 20, 30, 255]
        );
    }

    #[test]
    fn broken_png_is_refused() {
        let png = encode_png(&sample()).unwrap();
        assert!(decode_png(b"no image").is_err());
        assert!(decode_png(&png[..png.len() / 2]).is_err());
        assert!(write_png(b"").is_err());
    }

    #[test]
    fn png_is_measured_without_the_padding_behind_it() {
        let png = encode_png(&sample()).unwrap();
        let padded = [png.as_slice(), &[0; 13]].concat();
        assert_eq!(measure_png(&padded), Some((2, 2, png.len())));
        assert_eq!(measure_png(&png[..png.len() - 1]), None);
        assert_eq!(measure_png(b"\x89PNG\r\n\x1a\n"), None);
        let mut huge = png.clone();
        huge[16..24].fill(0x7F);
        assert_eq!(measure_png(&huge), None);
    }

    #[test]
    fn dib_round_trip_keeps_every_pixel() {
        assert_eq!(decode_dib(&encode_dib(&sample())), Some(sample()));
    }

    #[test]
    fn dib_rows_are_padded_and_start_at_the_bottom() {
        let rows = [1, 2, 3, 0, 4, 5, 6, 0];
        let expected = |rgba: [u8; 8]| {
            Some(Image {
                width: 1,
                height: 2,
                rgba: rgba.to_vec(),
            })
        };
        assert_eq!(decode_dib(&dib(1, 2, 24, 0, 0, &rows)), expected([6, 5, 4, 255, 3, 2, 1, 255]));
        assert_eq!(decode_dib(&dib(1, -2, 24, 0, 0, &rows)), expected([3, 2, 1, 255, 6, 5, 4, 255]));
    }

    #[test]
    fn dib_colour_formats() {
        let rgba = |bytes: Vec<u8>| decode_dib(&bytes).unwrap().rgba;
        // The fourth byte means nothing without an alpha mask.
        assert_eq!(rgba(dib(1, 1, 32, 0, 0, &[1, 2, 3, 77])), [3, 2, 1, 255]);
        assert_eq!(rgba(dib(1, 1, 16, 0, 0, &[0x00, 0x7C, 0, 0])), [255, 0, 0, 255]);
        let rgb565 = [0xF800u32, 0x07E0, 0x001F].map(u32::to_le_bytes).concat();
        assert_eq!(
            rgba(dib(1, 1, 16, 3, 0, &[rgb565.as_slice(), &[0xE0, 0x07, 0, 0]].concat())),
            [0, 255, 0, 255]
        );
        let palette = [0, 0, 0, 0, 30, 20, 10, 0];
        assert_eq!(
            rgba(dib(3, 1, 1, 0, 2, &[palette.as_slice(), &[0b0100_0000, 0, 0, 0]].concat())),
            [0, 0, 0, 255, 10, 20, 30, 255, 0, 0, 0, 255]
        );
        assert_eq!(
            rgba(dib(2, 1, 4, 0, 2, &[palette.as_slice(), &[0x10, 0, 0, 0]].concat())),
            [10, 20, 30, 255, 0, 0, 0, 255]
        );
    }

    #[test]
    fn masks_behind_a_large_header_are_skipped() {
        let mut dib = encode_dib(&sample());
        let masks = dib[40..52].to_vec();
        dib.splice(124..124, masks);
        assert_eq!(decode_dib(&dib), Some(sample()));
    }

    #[test]
    fn empty_alpha_channel_means_opaque() {
        let mut image = sample();
        image.rgba.chunks_mut(4).for_each(|pixel| pixel[3] = 0);
        let decoded = decode_dib(&encode_dib(&image)).unwrap();
        assert!(decoded.rgba.chunks(4).all(|pixel| pixel[3] == 255));
    }

    #[test]
    fn broken_dib_is_refused() {
        let good = dib(1, 1, 32, 0, 0, &[1, 2, 3, 4]);
        assert!(decode_dib(&good).is_some());
        assert!((0..good.len()).all(|len| decode_dib(&good[..len]).is_none()));
        assert!(decode_dib(&dib(0, 1, 32, 0, 0, &[0; 16])).is_none());
        assert!(decode_dib(&dib(-1, 1, 32, 0, 0, &[0; 16])).is_none());
        assert!(decode_dib(&dib(i32::MAX, i32::MIN, 32, 0, 0, &[0; 16])).is_none());
        assert!(decode_dib(&dib(1, 1, 8, 1, 0, &[0; 2000])).is_none());
        assert!(decode_dib(&dib(1, 1, 8, 0, u32::MAX, &[0; 2000])).is_none());
        // One colour in the palette, but the pixel asks for number 5.
        assert!(decode_dib(&dib(1, 1, 8, 0, 1, &[0, 0, 0, 0, 5, 0, 0, 0])).is_none());
    }

    #[test]
    fn text_round_trip() {
        assert_eq!(decode_text(&encode_text("Grüße 👋\r\n")).as_deref(), Some("Grüße 👋\r\n"));
        assert_eq!(decode_text(&encode_text("a\0b")).as_deref(), Some("ab"));
        assert_eq!(decode_text(&[encode_text("a"), encode_text("rest")].concat()).as_deref(), Some("a"));
        assert_eq!(decode_text(&encode_text("")), None);
        assert_eq!(decode_text(&[]), None);
    }

    #[test]
    fn huge_text_is_ignored() {
        let limit = MAX_TEXT_BYTES / 2;
        assert_eq!(decode_text(&encode_text(&"x".repeat(limit))).map(|t| t.len()), Some(limit));
        assert_eq!(decode_text(&encode_text(&"x".repeat(limit + 1))), None);
    }

    #[test]
    fn only_existing_files_are_copied() {
        assert!(matches!(write_files(&[]), Err(WinError::Invalid(_))));
        assert!(matches!(write_files(&["relative.txt".into()]), Err(WinError::Invalid(_))));
        let missing = std::env::temp_dir().join("noble-desktop-does-not-exist");
        assert!(matches!(write_files(&[missing]), Err(WinError::Invalid(_))));
    }
}
