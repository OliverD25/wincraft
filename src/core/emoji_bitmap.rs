//! An emoji in full colour, drawn by Windows itself and kept as an egui
//! texture. egui draws every glyph in one colour, so a colour emoji is
//! drawn once with Direct2D and DirectWrite (`ENABLE_COLOR_FONT`, the
//! Windows emoji font Segoe UI Emoji) into a bitmap, at the real pixel size
//! so it stays sharp at any display scale, and then painted as an image.
//!
//! windows-sys has neither Direct2D nor DirectWrite, so the two factories
//! are found by name in `d2d1.dll` and `dwrite.dll` and their interfaces are
//! reached through hand-declared vtable slots, as `core::com` does for the
//! shell. Only the few calls used here are declared.
//!
//! When Windows cannot draw it (no emoji font, no Direct2D), [`paint`]
//! falls back to the glyph in egui's own font, in one colour, and logs it
//! once.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Mutex, PoisonError};

use egui::{pos2, vec2, Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions};
use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use super::com::ComPtr;
use super::wide;

/// The font Windows draws emoji with.
pub const FONT: &str = "Segoe UI Emoji";
/// The font's file, to tell a missing font from a failed draw.
pub const FONT_FILE: &str = "seguiemj.ttf";

/// A drawn emoji: premultiplied RGBA, rows top to bottom, cut to the
/// pixels the emoji covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Bitmap {
    pub fn image(&self) -> ColorImage {
        ColorImage::from_rgba_premultiplied([self.width, self.height], &self.rgba)
    }
}

/// Whether Windows has the emoji font.
pub fn font_installed() -> bool {
    let fonts = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"))
        .join("Fonts");
    fonts.join(FONT_FILE).is_file()
}

// The IIDs of the two factories.
const IID_ID2D1_FACTORY: GUID = GUID::from_u128(0x06152247_6f50_465a_9245_118bfd3b6007);
const IID_IDWRITE_FACTORY: GUID = GUID::from_u128(0xb859ee5a_d838_4b5b_a2e8_1adc7d93db48);

// Vtable slots, counted from the start of each interface's vtable
// (IUnknown's three first), as in d2d1.h and dwrite.h.
const D2D_FACTORY_CREATE_DC_RENDER_TARGET: usize = 16;
const RT_CREATE_SOLID_COLOR_BRUSH: usize = 8;
const RT_DRAW_TEXT: usize = 27;
const RT_SET_TEXT_ANTIALIAS_MODE: usize = 34;
const RT_CLEAR: usize = 47;
const RT_BEGIN_DRAW: usize = 48;
const RT_END_DRAW: usize = 49;
const DC_RT_BIND_DC: usize = 57;
const DWRITE_CREATE_TEXT_FORMAT: usize = 15;
const FORMAT_SET_TEXT_ALIGNMENT: usize = 3;
const FORMAT_SET_PARAGRAPH_ALIGNMENT: usize = 4;
const FORMAT_SET_WORD_WRAPPING: usize = 5;

const DXGI_FORMAT_B8G8R8A8_UNORM: u32 = 87;
const D2D1_ALPHA_MODE_PREMULTIPLIED: u32 = 1;
const D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE: u32 = 2;
const D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT: u32 = 4;
const DWRITE_FONT_WEIGHT_NORMAL: u32 = 400;
const DWRITE_FONT_STRETCH_NORMAL: u32 = 5;
const DWRITE_TEXT_ALIGNMENT_CENTER: u32 = 2;
const DWRITE_PARAGRAPH_ALIGNMENT_CENTER: u32 = 2;
const DWRITE_WORD_WRAPPING_NO_WRAP: u32 = 1;

#[repr(C)]
struct PixelFormat {
    format: u32,
    alpha_mode: u32,
}

#[repr(C)]
struct RenderTargetProperties {
    kind: u32,
    pixel_format: PixelFormat,
    dpi_x: f32,
    dpi_y: f32,
    usage: u32,
    min_level: u32,
}

#[repr(C)]
struct ColorF {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

#[repr(C)]
struct RectF {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

/// The function in slot `slot` of the vtable of `object`.
///
/// # Safety
/// `object` must be a live COM pointer whose vtable has that slot, and `F`
/// the slot's true signature.
unsafe fn slot<F: Copy>(object: &ComPtr, slot: usize) -> F {
    let vtable = unsafe { *(object.as_raw() as *const *const *const c_void) };
    let entry = unsafe { *vtable.add(slot) };
    unsafe { std::mem::transmute_copy(&entry) }
}

fn ok(hr: HRESULT, what: &str) -> Result<(), String> {
    if hr >= 0 {
        Ok(())
    } else {
        Err(format!("{what} failed ({hr:#010x})"))
    }
}

/// A function of a system library, found by name.
fn function(library: &str, name: &std::ffi::CStr) -> Result<*const c_void, String> {
    let module = unsafe { LoadLibraryW(wide(library).as_ptr()) };
    if module.is_null() {
        return Err(format!("{library} is missing"));
    }
    unsafe { GetProcAddress(module, name.as_ptr().cast()) }
        .map(|f| f as *const c_void)
        .ok_or_else(|| format!("{library} has no {}", name.to_string_lossy()))
}

struct Factories {
    d2d: ComPtr,
    dwrite: ComPtr,
}

// Any thread may use a single threaded Direct2D factory while no other does,
// and `FACTORIES` lets in one at a time. DirectWrite's takes every thread.
unsafe impl Send for Factories {}

fn factories() -> Result<Factories, String> {
    #[cfg(test)]
    tests::note_made();
    type D2dCreate =
        unsafe extern "system" fn(u32, *const GUID, *const c_void, *mut *mut c_void) -> HRESULT;
    type DwriteCreate = unsafe extern "system" fn(u32, *const GUID, *mut *mut c_void) -> HRESULT;
    let d2d_create: D2dCreate =
        unsafe { std::mem::transmute(function("d2d1.dll", c"D2D1CreateFactory")?) };
    let dwrite_create: DwriteCreate =
        unsafe { std::mem::transmute(function("dwrite.dll", c"DWriteCreateFactory")?) };
    let mut raw = std::ptr::null_mut();
    // 0: single threaded. `FACTORIES` lets in one thread at a time.
    ok(
        unsafe { d2d_create(0, &IID_ID2D1_FACTORY, std::ptr::null(), &mut raw) },
        "D2D1CreateFactory",
    )?;
    let d2d = ComPtr::from_raw(raw).ok_or("D2D1CreateFactory gave nothing")?;
    let mut raw = std::ptr::null_mut();
    // 0: shared, so the system font list is read once for the process.
    ok(
        unsafe { dwrite_create(0, &IID_IDWRITE_FACTORY, &mut raw) },
        "DWriteCreateFactory",
    )?;
    let dwrite = ComPtr::from_raw(raw).ok_or("DWriteCreateFactory gave nothing")?;
    Ok(Factories { d2d, dwrite })
}

/// One pair for the whole process. A pair takes about 10 MB, and a pool
/// thread with one of its own keeps it: the switcher's icons are drawn on
/// whichever thread is free, and grew Fleet by 70 MB (measured 2026-12-29).
static FACTORIES: Mutex<Option<Result<Factories, String>>> = Mutex::new(None);

/// Draws `emoji` with Windows in full colour, about `pixels` tall, and cuts
/// the bitmap to what it covers. Err says what failed.
pub fn render(emoji: &str, pixels: u32) -> Result<Bitmap, String> {
    if emoji.is_empty() || !(4..=512).contains(&pixels) {
        return Err(format!("nothing to draw at {pixels} px"));
    }
    let mut kept = FACTORIES.lock().unwrap_or_else(PoisonError::into_inner);
    match kept.get_or_insert_with(factories) {
        Ok(factories) => draw(factories, emoji, pixels),
        Err(why) => Err(why.clone()),
    }
}

/// A GDI bitmap selected into its own memory DC, freed on drop.
struct Canvas {
    dc: windows_sys::Win32::Graphics::Gdi::HDC,
    bitmap: windows_sys::Win32::Graphics::Gdi::HBITMAP,
    old: windows_sys::Win32::Graphics::Gdi::HGDIOBJ,
    bits: *mut u8,
    side: i32,
}

impl Canvas {
    fn new(side: i32) -> Result<Canvas, String> {
        let dc = unsafe { CreateCompatibleDC(std::ptr::null_mut()) };
        if dc.is_null() {
            return Err("CreateCompatibleDC failed".to_string());
        }
        let mut info: BITMAPINFO = unsafe { std::mem::zeroed() };
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side,
            // Negative: rows from the top down.
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..unsafe { std::mem::zeroed() }
        };
        let mut bits = std::ptr::null_mut();
        let bitmap = unsafe {
            CreateDIBSection(
                dc,
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            )
        };
        if bitmap.is_null() || bits.is_null() {
            unsafe { DeleteDC(dc) };
            return Err("CreateDIBSection failed".to_string());
        }
        let old = unsafe { SelectObject(dc, bitmap) };
        Ok(Canvas {
            dc,
            bitmap,
            old,
            bits: bits.cast(),
            side,
        })
    }

    /// The pixels as BGRA, premultiplied.
    fn bgra(&self) -> &[u8] {
        let len = (self.side * self.side * 4) as usize;
        unsafe { std::slice::from_raw_parts(self.bits, len) }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

fn draw(factories: &Factories, emoji: &str, pixels: u32) -> Result<Bitmap, String> {
    // Room around the glyph, so nothing of it is cut; the bitmap is cut
    // to the glyph afterwards.
    let side = (pixels as f32 * 1.6).ceil() as i32;
    let canvas = Canvas::new(side)?;

    type CreateTextFormat = unsafe extern "system" fn(
        *mut c_void,
        *const u16,
        *mut c_void,
        u32,
        u32,
        u32,
        f32,
        *const u16,
        *mut *mut c_void,
    ) -> HRESULT;
    type SetU32 = unsafe extern "system" fn(*mut c_void, u32) -> HRESULT;
    let family = wide(FONT);
    let locale = wide("en-us");
    let mut raw = std::ptr::null_mut();
    let create: CreateTextFormat = unsafe { slot(&factories.dwrite, DWRITE_CREATE_TEXT_FORMAT) };
    ok(
        unsafe {
            create(
                factories.dwrite.as_raw(),
                family.as_ptr(),
                std::ptr::null_mut(),
                DWRITE_FONT_WEIGHT_NORMAL,
                0,
                DWRITE_FONT_STRETCH_NORMAL,
                // The emoji's square is about the em; 0.85 leaves its
                // ascent and descent inside `pixels`.
                pixels as f32 * 0.85,
                locale.as_ptr(),
                &mut raw,
            )
        },
        "CreateTextFormat",
    )?;
    let format = ComPtr::from_raw(raw).ok_or("CreateTextFormat gave nothing")?;
    unsafe {
        let set: SetU32 = slot(&format, FORMAT_SET_TEXT_ALIGNMENT);
        set(format.as_raw(), DWRITE_TEXT_ALIGNMENT_CENTER);
        let set: SetU32 = slot(&format, FORMAT_SET_PARAGRAPH_ALIGNMENT);
        set(format.as_raw(), DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let set: SetU32 = slot(&format, FORMAT_SET_WORD_WRAPPING);
        set(format.as_raw(), DWRITE_WORD_WRAPPING_NO_WRAP);
    }

    type CreateDcTarget = unsafe extern "system" fn(
        *mut c_void,
        *const RenderTargetProperties,
        *mut *mut c_void,
    ) -> HRESULT;
    let props = RenderTargetProperties {
        // 1: by the processor. The graphics card would cost about 150 MB of
        // memory and 600 handles (measured in a test of the switcher,
        // 2026-12-27) for a few small pictures.
        kind: 1,
        pixel_format: PixelFormat {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alpha_mode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        // 96 DPI: one DIP is one pixel.
        dpi_x: 96.0,
        dpi_y: 96.0,
        usage: 0,
        min_level: 0,
    };
    let mut raw = std::ptr::null_mut();
    let create: CreateDcTarget =
        unsafe { slot(&factories.d2d, D2D_FACTORY_CREATE_DC_RENDER_TARGET) };
    ok(
        unsafe { create(factories.d2d.as_raw(), &props, &mut raw) },
        "CreateDCRenderTarget",
    )?;
    let target = ComPtr::from_raw(raw).ok_or("CreateDCRenderTarget gave nothing")?;

    type BindDc = unsafe extern "system" fn(*mut c_void, *mut c_void, *const RECT) -> HRESULT;
    let bind: BindDc = unsafe { slot(&target, DC_RT_BIND_DC) };
    let whole = RECT {
        left: 0,
        top: 0,
        right: side,
        bottom: side,
    };
    ok(
        unsafe { bind(target.as_raw(), canvas.dc, &whole) },
        "BindDC",
    )?;

    type CreateBrush = unsafe extern "system" fn(
        *mut c_void,
        *const ColorF,
        *const c_void,
        *mut *mut c_void,
    ) -> HRESULT;
    let black = ColorF {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let mut raw = std::ptr::null_mut();
    let create: CreateBrush = unsafe { slot(&target, RT_CREATE_SOLID_COLOR_BRUSH) };
    ok(
        unsafe { create(target.as_raw(), &black, std::ptr::null(), &mut raw) },
        "CreateSolidColorBrush",
    )?;
    let brush = ComPtr::from_raw(raw).ok_or("CreateSolidColorBrush gave nothing")?;

    type Plain = unsafe extern "system" fn(*mut c_void);
    type SetMode = unsafe extern "system" fn(*mut c_void, u32);
    type Clear = unsafe extern "system" fn(*mut c_void, *const ColorF);
    type DrawText = unsafe extern "system" fn(
        *mut c_void,
        *const u16,
        u32,
        *mut c_void,
        *const RectF,
        *mut c_void,
        u32,
        u32,
    );
    type EndDraw = unsafe extern "system" fn(*mut c_void, *mut u64, *mut u64) -> HRESULT;
    let text: Vec<u16> = emoji.encode_utf16().collect();
    let room = RectF {
        left: 0.0,
        top: 0.0,
        right: side as f32,
        bottom: side as f32,
    };
    let clear = ColorF {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    let hr = unsafe {
        let t = target.as_raw();
        let begin: Plain = slot(&target, RT_BEGIN_DRAW);
        begin(t);
        let mode: SetMode = slot(&target, RT_SET_TEXT_ANTIALIAS_MODE);
        mode(t, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let wipe: Clear = slot(&target, RT_CLEAR);
        wipe(t, &clear);
        let draw_text: DrawText = slot(&target, RT_DRAW_TEXT);
        draw_text(
            t,
            text.as_ptr(),
            text.len() as u32,
            format.as_raw(),
            &room,
            brush.as_raw(),
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            0,
        );
        let end: EndDraw = slot(&target, RT_END_DRAW);
        end(t, std::ptr::null_mut(), std::ptr::null_mut())
    };
    ok(hr, "EndDraw")?;
    let bitmap = cut(canvas.bgra(), side as usize).ok_or("the emoji drew no pixels")?;
    Ok(bitmap)
}

/// The BGRA square `side` wide cut to its pixels that are not clear, as
/// RGBA; None when every pixel is clear.
pub fn cut(bgra: &[u8], side: usize) -> Option<Bitmap> {
    let alpha = |x: usize, y: usize| bgra[(y * side + x) * 4 + 3];
    let rows: Vec<usize> = (0..side)
        .filter(|&y| (0..side).any(|x| alpha(x, y) > 0))
        .collect();
    let cols: Vec<usize> = (0..side)
        .filter(|&x| (0..side).any(|y| alpha(x, y) > 0))
        .collect();
    let (&top, &bottom) = (rows.first()?, rows.last()?);
    let (&left, &right) = (cols.first()?, cols.last()?);
    let (width, height) = (right - left + 1, bottom - top + 1);
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in top..=bottom {
        for x in left..=right {
            let at = (y * side + x) * 4;
            rgba.extend_from_slice(&[bgra[at + 2], bgra[at + 1], bgra[at], bgra[at + 3]]);
        }
    }
    Some(Bitmap {
        width,
        height,
        rgba,
    })
}

/// The textures drawn so far, by emoji and pixel size.
#[derive(Clone, Default)]
struct Cache(Arc<Mutex<Textures>>);

/// None for an emoji Windows could not draw.
type Textures = HashMap<(String, u32), Option<TextureHandle>>;

fn cache_id() -> egui::Id {
    egui::Id::new("wincraft-emoji-bitmaps")
}

static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The texture of `emoji` at `pixels`, drawn on first use.
fn texture(ctx: &egui::Context, emoji: &str, pixels: u32) -> Option<TextureHandle> {
    let cache = ctx.data_mut(|data| data.get_temp_mut_or_default::<Cache>(cache_id()).clone());
    let mut map = cache.0.lock().ok()?;
    map.entry((emoji.to_string(), pixels))
        .or_insert_with(|| match render(emoji, pixels) {
            Ok(bitmap) => Some(ctx.load_texture(
                format!("emoji-{emoji}-{pixels}"),
                bitmap.image(),
                TextureOptions::LINEAR,
            )),
            Err(why) => {
                if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    let font = if font_installed() { "there" } else { "missing" };
                    log::warn!(
                        "emoji: Windows could not draw it in colour ({why}; the emoji font is {font}); one colour instead"
                    );
                }
                None
            }
        })
        .clone()
}

/// Paints `emoji` in full colour, centred in `rect` and as tall as the
/// smaller side, at `opacity` (1.0 is solid). Falls back to egui's glyph in
/// `fallback` when Windows cannot draw it.
pub fn paint(
    painter: &Painter,
    rect: Rect,
    emoji: &str,
    opacity: f32,
    fallback: (egui::FontId, Color32),
) {
    let ctx = painter.ctx();
    let scale = ctx.pixels_per_point();
    let side = rect.width().min(rect.height());
    let pixels = (side * scale).round().max(1.0) as u32;
    let tint = Color32::WHITE.gamma_multiply(opacity);
    if let Some(texture) = texture(ctx, emoji, pixels) {
        let [w, h] = texture.size();
        // The bitmap is in pixels; one pixel of it is one pixel on screen,
        // unless it is larger than the room.
        let mut size = vec2(w as f32, h as f32) / scale;
        let fit = (side / size.x.max(size.y)).min(1.0);
        size *= fit;
        let at = rect.center() - size / 2.0;
        // Whole pixels, so the bitmap is not blurred.
        let at = pos2(
            (at.x * scale).round() / scale,
            (at.y * scale).round() / scale,
        );
        painter.image(
            texture.id(),
            Rect::from_min_size(at, size),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            tint,
        );
        return;
    }
    let (font, colour) = fallback;
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        emoji,
        font,
        colour.gamma_multiply(opacity),
    );
}

#[cfg(test)]
mod tests;
