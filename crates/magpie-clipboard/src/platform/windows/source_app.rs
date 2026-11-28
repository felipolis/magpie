//! Identifying the application a copy came from.
//!
//! The clipboard owner is the window that last emptied the clipboard; its
//! process is the source. Applications that open the clipboard without a
//! window leave no owner, and then the foreground window is the best guess.
//! The result is display metadata, so a wrong guess is harmless.
#![allow(
    unsafe_code,
    reason = "process, version-information and icon lookups are Win32 calls"
)]

use std::collections::HashMap;
use std::ffi::OsString;
use std::iter;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use magpie_core::{PngImage, SourceApp};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
    GetObjectW, HBITMAP, HDC, ReleaseDC,
};
use windows::Win32::Storage::FileSystem::{
    FILE_FLAGS_AND_ATTRIBUTES, GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetForegroundWindow, GetIconInfo, GetWindowThreadProcessId, HICON, ICONINFO,
};
use windows::core::{PCWSTR, PWSTR};

/// Longest path Windows returns for a process image, in UTF-16 units.
const MAX_IMAGE_PATH: usize = 32_768;
/// The icon pixels are requested as 32-bit BGRA.
const ICON_BITS_PER_PIXEL: u16 = 32;
const BYTES_PER_PIXEL: usize = 4;
/// The version-information language tried when a file lists none: US
/// English with the Unicode code page.
const FALLBACK_TRANSLATION: (u16, u16) = (0x0409, 0x04B0);

/// Where a clipboard change came from.
#[derive(Debug)]
pub(super) enum Origin {
    /// Magpie itself; the change must not be recorded.
    Magpie,
    Application(SourceApp),
    Unknown,
}

/// Resolves processes to applications, remembering each executable so its
/// name and icon are read only once.
#[derive(Debug, Default)]
pub(super) struct SourceResolver {
    known: HashMap<PathBuf, SourceApp>,
}

impl SourceResolver {
    pub(super) fn resolve(&mut self) -> Origin {
        let Some(process) = clipboard_owner_process().or_else(foreground_process) else {
            return Origin::Unknown;
        };
        if process == std::process::id() {
            return Origin::Magpie;
        }
        let Some(path) = process_image_path(process) else {
            return Origin::Unknown;
        };
        let app = self
            .known
            .entry(path)
            .or_insert_with_key(|path| describe(path))
            .clone();
        Origin::Application(app)
    }
}

fn describe(path: &Path) -> SourceApp {
    let name = file_description(path).unwrap_or_else(|| {
        path.file_stem()
            .map_or_else(|| path.to_string_lossy(), |stem| stem.to_string_lossy())
            .into_owned()
    });
    SourceApp {
        identity: path.to_string_lossy().into_owned(),
        name,
        icon: file_icon(path),
    }
}

fn clipboard_owner_process() -> Option<u32> {
    let owner = clipboard_win::get_owner()?;
    window_process(HWND(owner.as_ptr()))
}

fn foreground_process() -> Option<u32> {
    // SAFETY: GetForegroundWindow takes no arguments and only reads state.
    let window = unsafe { GetForegroundWindow() };
    if window.is_invalid() {
        None
    } else {
        window_process(window)
    }
}

fn window_process(window: HWND) -> Option<u32> {
    let mut process = 0;
    // SAFETY: `process` is a valid place for the id; an invalid window makes
    // the call return 0 without writing.
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&raw mut process)) };
    (thread != 0 && process != 0).then_some(process)
}

fn process_image_path(process: u32) -> Option<PathBuf> {
    // SAFETY: OpenProcess has no memory arguments; the handle is closed by
    // `OwnedHandle` when it goes out of scope.
    let handle = OwnedHandle(
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) }.ok()?,
    );
    let mut buffer = vec![0_u16; MAX_IMAGE_PATH];
    let mut length = u32::try_from(buffer.len()).ok()?;
    // SAFETY: `buffer` holds `length` UTF-16 units, and the call writes at
    // most that many, then stores the count it wrote back in `length`.
    unsafe {
        QueryFullProcessImageNameW(
            handle.0,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &raw mut length,
        )
    }
    .ok()?;
    buffer.truncate(usize::try_from(length).ok()?);
    Some(PathBuf::from(OsString::from_wide(&buffer)))
}

/// The "File description" of an executable: the name its publisher gave it.
fn file_description(path: &Path) -> Option<String> {
    let file = wide(path.as_os_str());
    // SAFETY: `file` is NUL-terminated and outlives the call.
    let size = unsafe { GetFileVersionInfoSizeW(PCWSTR(file.as_ptr()), None) };
    if size == 0 {
        return None;
    }
    let mut block = vec![0_u8; usize::try_from(size).ok()?];
    // SAFETY: `block` is exactly `size` bytes long, as the call requires.
    unsafe { GetFileVersionInfoW(PCWSTR(file.as_ptr()), None, size, block.as_mut_ptr().cast()) }
        .ok()?;

    translations(&block)
        .into_iter()
        .chain(iter::once(FALLBACK_TRANSLATION))
        .find_map(|(language, code_page)| {
            let key = format!("\\StringFileInfo\\{language:04x}{code_page:04x}\\FileDescription");
            query_string(&block, &key)
        })
        .filter(|name| !name.is_empty())
}

/// The language and code-page pairs a version-information block lists.
fn translations(block: &[u8]) -> Vec<(u16, u16)> {
    let Some((pointer, length)) = query_value(block, "\\VarFileInfo\\Translation") else {
        return Vec::new();
    };
    let count = usize::try_from(length).unwrap_or(0) / size_of::<[u16; 2]>();
    // SAFETY: VerQueryValueW points inside `block` at `length` bytes of
    // aligned (language, code page) pairs, valid while `block` lives.
    let pairs = unsafe { std::slice::from_raw_parts(pointer.cast::<[u16; 2]>(), count) };
    pairs
        .iter()
        .map(|&[language, code_page]| (language, code_page))
        .collect()
}

fn query_string(block: &[u8], key: &str) -> Option<String> {
    let (pointer, length) = query_value(block, key)?;
    // SAFETY: for string values VerQueryValueW points inside `block` at
    // `length` UTF-16 units, valid while `block` lives.
    let units =
        unsafe { std::slice::from_raw_parts(pointer.cast::<u16>(), usize::try_from(length).ok()?) };
    let text = String::from_utf16_lossy(units);
    Some(text.trim_end_matches('\0').trim().to_owned())
}

/// Looks up a value in a version-information block: a pointer into the
/// block and the value's length, in the unit the value type uses.
fn query_value(block: &[u8], key: &str) -> Option<(*const std::ffi::c_void, u32)> {
    let key = wide(key.as_ref());
    let mut pointer = std::ptr::null_mut();
    let mut length = 0;
    // SAFETY: `block` came from GetFileVersionInfoW and `key` is
    // NUL-terminated; both outlive the call.
    let found = unsafe {
        VerQueryValueW(
            block.as_ptr().cast(),
            PCWSTR(key.as_ptr()),
            &raw mut pointer,
            &raw mut length,
        )
    };
    (found.as_bool() && !pointer.is_null() && length > 0).then_some((pointer.cast_const(), length))
}

/// The icon Explorer shows for the executable.
fn file_icon(path: &Path) -> Option<PngImage> {
    let _apartment = ComApartment::enter();
    let file = wide(path.as_os_str());
    let mut info = SHFILEINFOW::default();
    let info_size = u32::try_from(size_of::<SHFILEINFOW>()).ok()?;
    // SAFETY: `file` is NUL-terminated and `info` is a writable SHFILEINFOW
    // of the size passed; the returned icon is destroyed by `OwnedIcon`.
    let found = unsafe {
        SHGetFileInfoW(
            PCWSTR(file.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&raw mut info),
            info_size,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if found == 0 || info.hIcon.is_invalid() {
        return None;
    }
    let icon = OwnedIcon(info.hIcon);
    icon_image(&icon)
        .inspect_err(|error| tracing::debug!(%error, path = %path.display(), "no icon"))
        .ok()
}

fn icon_image(icon: &OwnedIcon) -> Result<PngImage, IconError> {
    let mut info = ICONINFO::default();
    // SAFETY: `icon` is a live icon and `info` is writable; the bitmaps it
    // returns are deleted by `OwnedBitmap`.
    unsafe { GetIconInfo(icon.0, &raw mut info) }.map_err(|_| IconError::Info)?;
    let color = OwnedBitmap(info.hbmColor);
    let mask = OwnedBitmap(info.hbmMask);
    if color.0.is_invalid() {
        return Err(IconError::Monochrome);
    }

    let (width, height) = bitmap_size(&color)?;
    let screen = ScreenDc::new()?;
    let mut pixels = bitmap_pixels(&screen, &color, width, height)?;
    // Icons without an alpha channel mark transparency in their mask.
    if pixels
        .as_chunks::<BYTES_PER_PIXEL>()
        .0
        .iter()
        .all(|[.., alpha]| *alpha == 0)
    {
        let mask_pixels = bitmap_pixels(&screen, &mask, width, height)?;
        for (pixel, [mask_blue, ..]) in pixels
            .as_chunks_mut::<BYTES_PER_PIXEL>()
            .0
            .iter_mut()
            .zip(mask_pixels.as_chunks::<BYTES_PER_PIXEL>().0)
        {
            pixel[3] = if *mask_blue == 0 { u8::MAX } else { 0 };
        }
    }
    for pixel in pixels.as_chunks_mut::<BYTES_PER_PIXEL>().0 {
        pixel.swap(0, 2); // BGRA to RGBA.
    }
    let width = u32::try_from(width).map_err(|_| IconError::Size)?;
    let height = u32::try_from(height).map_err(|_| IconError::Size)?;
    PngImage::from_rgba(width, height, pixels).map_err(|_| IconError::Encoding)
}

fn bitmap_size(bitmap: &OwnedBitmap) -> Result<(i32, i32), IconError> {
    let mut description = BITMAP::default();
    let description_size = i32::try_from(size_of::<BITMAP>()).map_err(|_| IconError::Size)?;
    // SAFETY: `description` is a writable BITMAP of the size passed.
    let written = unsafe {
        GetObjectW(
            bitmap.0.into(),
            description_size,
            Some((&raw mut description).cast()),
        )
    };
    if written == 0 || description.bmWidth <= 0 || description.bmHeight <= 0 {
        return Err(IconError::Size);
    }
    Ok((description.bmWidth, description.bmHeight))
}

/// The bitmap as top-down 32-bit BGRA rows.
fn bitmap_pixels(
    screen: &ScreenDc,
    bitmap: &OwnedBitmap,
    width: i32,
    height: i32,
) -> Result<Vec<u8>, IconError> {
    let rows = u32::try_from(height).map_err(|_| IconError::Size)?;
    let pixel_count = usize::try_from(width).map_err(|_| IconError::Size)?
        * usize::try_from(height).map_err(|_| IconError::Size)?;
    let mut pixels = vec![0_u8; pixel_count * BYTES_PER_PIXEL];
    let mut format = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).map_err(|_| IconError::Size)?,
            biWidth: width,
            // A negative height asks for rows from the top.
            biHeight: -height,
            biPlanes: 1,
            biBitCount: ICON_BITS_PER_PIXEL,
            biCompression: BI_RGB.0,
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    };
    // SAFETY: `pixels` holds `rows` rows of `width` 32-bit pixels, matching
    // the format described in `format`.
    let copied = unsafe {
        GetDIBits(
            screen.0,
            bitmap.0,
            0,
            rows,
            Some(pixels.as_mut_ptr().cast()),
            &raw mut format,
            DIB_RGB_COLORS,
        )
    };
    if copied == 0 {
        return Err(IconError::Pixels);
    }
    Ok(pixels)
}

/// Encodes a string or OS string as NUL-terminated UTF-16.
fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
    value.encode_wide().chain(iter::once(0)).collect()
}

#[derive(Debug, thiserror::Error)]
enum IconError {
    #[error("the icon has no readable bitmaps")]
    Info,
    #[error("the icon is monochrome")]
    Monochrome,
    #[error("the icon has an invalid size")]
    Size,
    #[error("no device context is available")]
    DeviceContext,
    #[error("the icon pixels could not be read")]
    Pixels,
    #[error("the icon could not be encoded")]
    Encoding,
}

/// COM initialized on the current thread for as long as this lives, which
/// `SHGetFileInfoW` requires. A thread that already chose another threading
/// model keeps it, and is then not uninitialized here.
struct ComApartment {
    initialized: bool,
}

impl ComApartment {
    fn enter() -> Self {
        // SAFETY: the reserved argument must be null; every successful call
        // is balanced by CoUninitialize in `drop`.
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self {
            initialized: result.is_ok(),
        }
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: balances the successful CoInitializeEx in `enter`, on
            // the same thread, since the guard is not `Send`.
            unsafe { CoUninitialize() };
        }
    }
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // SAFETY: the handle came from OpenProcess and is closed only here.
        if let Err(error) = unsafe { CloseHandle(self.0) } {
            tracing::debug!(%error, "could not close a process handle");
        }
    }
}

struct OwnedIcon(HICON);

impl Drop for OwnedIcon {
    fn drop(&mut self) {
        // SAFETY: the icon came from SHGetFileInfoW, which hands ownership
        // to the caller, and is destroyed only here.
        if let Err(error) = unsafe { DestroyIcon(self.0) } {
            tracing::debug!(%error, "could not destroy an icon");
        }
    }
}

struct OwnedBitmap(HBITMAP);

impl Drop for OwnedBitmap {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: the bitmap came from GetIconInfo, which hands ownership
            // to the caller, and is deleted only here.
            let deleted = unsafe { DeleteObject(self.0.into()) };
            if !deleted.as_bool() {
                tracing::debug!("could not delete an icon bitmap");
            }
        }
    }
}

/// The screen's device context, needed to convert bitmaps.
struct ScreenDc(HDC);

impl ScreenDc {
    fn new() -> Result<Self, IconError> {
        // SAFETY: passing no window asks for the whole screen's context.
        let context = unsafe { GetDC(None) };
        if context.is_invalid() {
            Err(IconError::DeviceContext)
        } else {
            Ok(Self(context))
        }
    }
}

impl Drop for ScreenDc {
    fn drop(&mut self) {
        // SAFETY: the context came from GetDC(None) and is released once.
        unsafe { ReleaseDC(None, self.0) };
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::Graphics::Gdi::CreateBitmap;
    use windows::Win32::UI::WindowsAndMessaging::CreateIconIndirect;

    use super::*;

    const SIZE: i32 = 2;
    const BLUE_GREEN_RED_OPAQUE: [u8; 4] = [10, 20, 30, 255];
    const BLUE_GREEN_RED_NO_ALPHA: [u8; 4] = [10, 20, 30, 0];
    /// A 2×2 one-bit mask, rows padded to 16 bits: top row opaque (0), bottom
    /// row transparent (1).
    const TOP_ROW_OPAQUE_MASK: [u8; 4] = [0b0000_0000, 0, 0b1100_0000, 0];
    const FULLY_OPAQUE_MASK: [u8; 4] = [0; 4];

    /// Builds a 2×2 icon from top-down BGRA pixels and a one-bit mask.
    fn icon(pixel: [u8; 4], mask: &[u8; 4]) -> OwnedIcon {
        let pixels = pixel.repeat(4);
        // SAFETY: `pixels` holds 2×2 32-bit pixels and `mask` 2 rows of a
        // 16-bit-aligned one-bit bitmap, as described to CreateBitmap; both
        // outlive the calls, which copy them.
        let (color, mask) = unsafe {
            (
                OwnedBitmap(CreateBitmap(
                    SIZE,
                    SIZE,
                    1,
                    32,
                    Some(pixels.as_ptr().cast()),
                )),
                OwnedBitmap(CreateBitmap(SIZE, SIZE, 1, 1, Some(mask.as_ptr().cast()))),
            )
        };
        let info = ICONINFO {
            fIcon: true.into(),
            hbmMask: mask.0,
            hbmColor: color.0,
            ..ICONINFO::default()
        };
        // SAFETY: `info` names two live bitmaps of the same size; the call
        // copies them, so they are still deleted by their owners afterwards.
        OwnedIcon(unsafe { CreateIconIndirect(&raw const info) }.expect("icon is created"))
    }

    fn rgba(image: &PngImage) -> Vec<[u8; 4]> {
        let pixels = image.to_rgba().expect("png decodes");
        pixels.pixels().map(|pixel| pixel.0).collect()
    }

    #[test]
    fn icons_become_rgba_images() {
        let image = icon_image(&icon(BLUE_GREEN_RED_OPAQUE, &FULLY_OPAQUE_MASK)).expect("converts");

        assert_eq!((image.width(), image.height()), (2, 2));
        assert_eq!(rgba(&image), [[30, 20, 10, 255]; 4]);
    }

    #[test]
    fn icons_without_alpha_take_transparency_from_their_mask() {
        let image =
            icon_image(&icon(BLUE_GREEN_RED_NO_ALPHA, &TOP_ROW_OPAQUE_MASK)).expect("converts");

        let alphas: Vec<u8> = rgba(&image).iter().map(|[.., alpha]| *alpha).collect();
        assert_eq!(alphas, [255, 255, 0, 0]);
    }

    #[test]
    fn the_running_executable_is_described() {
        let path = std::env::current_exe().expect("test executable");
        let app = describe(&path);
        assert_eq!(app.identity, path.to_string_lossy());
        assert_ne!(app.name, "");
    }

    #[test]
    #[ignore = "asks the Windows shell for an icon, which CI runners do not always provide"]
    fn system_applications_have_a_name_and_an_icon() {
        let windir = std::env::var_os("WINDIR").expect("WINDIR is set on Windows");
        let notepad = Path::new(&windir).join("System32").join("notepad.exe");
        let app = describe(&notepad);
        // The description is localized, so only its presence is checked.
        assert_ne!(app.name, "");
        let icon = app.icon.expect("notepad has an icon");
        assert!(icon.width() > 0 && icon.height() > 0);
    }

    #[test]
    fn this_process_resolves_to_its_own_path() {
        let path = process_image_path(std::process::id()).expect("own process is readable");
        assert_eq!(path, std::env::current_exe().expect("test executable"));
    }
}
