//! Drawing helpers: colours, Runtime-aware text, sprites anchored at the
//! feet, cropped backgrounds and sound effects.

use raylib_sys::{self as ffi, Color, Rectangle, Texture2D, Vector2};
use rayui::{paint::Painter, platform::fonts::{Fonts, Weight}, theme::Theme};
use std::cell::{Cell, RefCell, RefMut};
use std::ffi::CString;
use std::path::{Path, PathBuf};

pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    rgba(r, g, b, 255)
}

pub const WHITE: Color = rgb(255, 255, 255);

pub fn fade(c: Color, k: f32) -> Color {
    Color { a: (c.a as f32 * k.clamp(0.0, 1.0)) as u8, ..c }
}

pub fn v(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}

pub fn rect(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle { x, y, width, height }
}

pub fn cstr(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}

pub fn fill(x: f32, y: f32, w: f32, h: f32, c: Color) {
    unsafe { ffi::DrawRectangleRec(rect(x, y, w, h), c) }
}

pub fn frame(x: f32, y: f32, w: f32, h: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawRectangleLinesEx(rect(x, y, w, h), thick, c) }
}

pub fn vgrad(x: f32, y: f32, w: f32, h: f32, top: Color, bottom: Color) {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let w0 = ((x + w).ceil() as i32 - x0).max(0);
    let h0 = ((y + h).ceil() as i32 - y0).max(0);
    unsafe { ffi::DrawRectangleGradientV(x0, y0, w0, h0, top, bottom) }
}

pub fn hgrad(x: f32, y: f32, w: f32, h: f32, left: Color, right: Color) {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let w0 = ((x + w).ceil() as i32 - x0).max(0);
    let h0 = ((y + h).ceil() as i32 - y0).max(0);
    unsafe { ffi::DrawRectangleGradientH(x0, y0, w0, h0, left, right) }
}

pub fn circle(x: f32, y: f32, r: f32, c: Color) {
    unsafe { ffi::DrawCircleV(v(x, y), r, c) }
}

pub fn ring(x: f32, y: f32, inner: f32, outer: f32, from: f32, to: f32, c: Color) {
    unsafe { ffi::DrawRing(v(x, y), inner, outer, from, to, 24, c) }
}

pub fn line(x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, c: Color) {
    unsafe { ffi::DrawLineEx(v(x0, y0), v(x1, y1), thick, c) }
}

pub fn ellipse(x: f32, y: f32, rx: f32, ry: f32, c: Color) {
    unsafe { ffi::DrawEllipse(x.round() as i32, y.round() as i32, rx, ry, c) }
}

/// Draws with additive blending, for glows and hit flashes.
pub fn additive(draw: impl FnOnce()) {
    unsafe { ffi::BeginBlendMode(ffi::BlendMode::BLEND_ADDITIVE as i32) };
    draw();
    unsafe { ffi::EndBlendMode() };
}

/// The package folder: `GIZLET_APP_DIR`, else the folder holding `assets`
/// next to the program, else the working directory.
pub fn app_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("GIZLET_APP_DIR") {
        return d.into();
    }
    if let Some(bin) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        for d in [bin.clone(), bin.parent().map(Path::to_path_buf).unwrap_or(bin)] {
            if d.join("assets").is_dir() {
                return d;
            }
        }
    }
    PathBuf::from(".")
}

pub fn load_texture(path: &Path) -> Texture2D {
    unsafe {
        let t = ffi::LoadTexture(cstr(&path.to_string_lossy()).as_ptr());
        ffi::SetTextureFilter(t, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
        t
    }
}

/// Fills `x, y, w, h` with the middle of `t`, cropped to keep its aspect.
pub fn cover(t: Texture2D, x: f32, y: f32, w: f32, h: f32, tint: Color) {
    let (tw, th) = (t.width as f32, t.height as f32);
    if tw <= 0.0 || th <= 0.0 {
        fill(x, y, w, h, rgb(20, 14, 40));
        return;
    }
    let (sw, sh) = if tw / th > w / h { (th * w / h, th) } else { (tw, tw * h / w) };
    let src = rect((tw - sw) / 2.0, (th - sh) * 0.8, sw, sh);
    unsafe { ffi::DrawTexturePro(t, src, rect(x, y, w, h), v(0.0, 0.0), 0.0, tint) }
}

/// A fighter frame and the x of the middle of its feet, in texture pixels.
pub struct Sprite {
    pub tex: Texture2D,
    pub ax: f32,
}

pub fn load_sprite(path: &Path) -> Sprite {
    unsafe {
        let img = ffi::LoadImage(cstr(&path.to_string_lossy()).as_ptr());
        let (w, h) = (img.width, img.height);
        let mut ax = w as f32 / 2.0;
        if w > 0 && h > 0 {
            let colors = ffi::LoadImageColors(img);
            let px = std::slice::from_raw_parts(colors, (w * h) as usize);
            let (mut lo, mut hi) = (w, -1);
            for y in (h - (h / 14).max(4)).max(0)..h {
                for x in 0..w {
                    if px[(y * w + x) as usize].a > 128 {
                        lo = lo.min(x);
                        hi = hi.max(x);
                    }
                }
            }
            ffi::UnloadImageColors(colors);
            if hi >= lo {
                ax = (lo + hi) as f32 / 2.0;
            }
        }
        let tex = ffi::LoadTextureFromImage(img);
        ffi::UnloadImage(img);
        ffi::SetTextureFilter(tex, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
        Sprite { tex, ax }
    }
}

/// Draws `s` with its feet at `x, y`, mirrored to face left when `flip`.
pub fn sprite(s: &Sprite, x: f32, y: f32, scale: f32, flip: bool, rot: f32, tint: Color) {
    let (w, h) = (s.tex.width as f32, s.tex.height as f32);
    let src = rect(0.0, 0.0, if flip { -w } else { w }, h);
    let ox = if flip { w - s.ax } else { s.ax } * scale;
    unsafe { ffi::DrawTexturePro(s.tex, src, rect(x, y, w * scale, h * scale), v(ox, h * scale), rot, tint) }
}

/// The head and shoulders of `s` in `x, y, w, h`.
pub fn portrait(s: &Sprite, x: f32, y: f32, w: f32, h: f32, flip: bool) {
    let (tw, th) = (s.tex.width as f32, s.tex.height as f32);
    if tw <= 0.0 {
        return;
    }
    let sh = th * 0.42;
    let sw = (sh * w / h).min(tw);
    let sx = (s.ax - sw / 2.0).clamp(0.0, tw - sw);
    let src = rect(sx, 0.0, if flip { -sw } else { sw }, sh);
    unsafe { ffi::DrawTexturePro(s.tex, src, rect(x, y, w, h), v(0.0, 0.0), 0.0, WHITE) }
}

pub struct Text {
    painter: RefCell<Painter>,
    ui_scale: Cell<f32>,
}

impl Text {
    pub fn load(sources: &[&str]) -> Text {
        let mut painter = Painter::new(Fonts::new(sources.iter().copied()), Theme::default());
        painter.scale = 1.0;
        painter.dpi = 1.0;
        Text { painter: RefCell::new(painter), ui_scale: Cell::new(1.0) }
    }

    pub fn begin_frame(&self, ui_scale: f32, dpi: f32) {
        let ui_scale = ui_scale.max(0.25);
        let dpi = dpi.max(1.0);
        self.ui_scale.set(ui_scale);
        let mut painter = self.painter.borrow_mut();
        painter.scale = 1.0;
        painter.dpi = dpi;
        painter.fonts.sync_body_bucket_for_scale(ui_scale, dpi);
        painter.begin_frame();
    }

    fn painter(&self, size: f32) -> (RefMut<'_, Painter>, Weight) {
        let painter = self.painter.borrow_mut();
        // Decide Regular vs Bold from the unscaled logical size so typography
        // weight stays consistent from 640×480 to 4K.
        let weight = if size / self.ui_scale.get() <= 26.0 { Weight::Regular } else { Weight::Bold };
        (painter, weight)
    }

    pub fn width(&self, s: &str, size: f32) -> f32 {
        let (mut painter, weight) = self.painter(size);
        painter.measure(s, size, weight)
    }

    pub fn draw(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let (mut painter, weight) = self.painter(size);
        painter.text(s, x, y, size, weight, c);
    }

    pub fn in_box(&self, text: &str, bounds: Rectangle, sizes: &[f32], color: Color) {
        for (idx, &size) in sizes.iter().enumerate() {
            let last = idx + 1 == sizes.len();
            let (mut painter, weight) = self.painter(size);
            let lines = if painter.measure(text, size, weight) <= bounds.width && !text.contains('\n') {
                vec![text.to_owned()]
            } else {
                painter.wrap(text, bounds.width, size, weight)
            };
            let capacity = (bounds.height / size) as usize;
            if (capacity == 0 || lines.len() > capacity) && !last {
                continue;
            }
            let count = lines.len().min(capacity.max(1));
            let top = bounds.y + (bounds.height - count as f32 * size) / 2.0;
            for (index, line) in lines.iter().take(count).enumerate() {
                let shortened;
                let line = if index + 1 == count && count < lines.len() {
                    shortened = painter.fit(&format!("{line}…"), bounds.width, size, weight);
                    &shortened
                } else {
                    line
                };
                painter.text_center(line, bounds.x + bounds.width / 2.0, top + (index as f32 + 0.5) * size, size, weight, color);
            }
            break;
        }
    }

    pub fn center(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) {
        self.draw(s, cx - self.width(s, size) / 2.0, y, size, c);
    }

    /// Draws `s` centered horizontally at `cx`, shrinking the font size only if
    /// needed to stay within `max_w`.
    pub fn center_fit(&self, s: &str, cx: f32, y: f32, max_w: f32, size: f32, c: Color) {
        let w = self.width(s, size);
        let fitted = if w > max_w && w > 0.0 { (size * max_w / w).max(8.0) } else { size };
        self.center(s, cx, y + (size - fitted) * 0.5, fitted, c);
    }

    pub fn right(&self, s: &str, rx: f32, y: f32, size: f32, c: Color) {
        self.draw(s, rx - self.width(s, size), y, size, c);
    }

    pub fn outlined(&self, s: &str, x: f32, y: f32, size: f32, c: Color, outline: Color) {
        let d = (size / 18.0).max(1.5 * self.ui_scale.get());
        let dirs = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)];
        for (dx, dy) in dirs {
            self.draw(s, x + dx * d, y + dy * d, size, outline);
        }
        if d > 2.2 {
            let inner = d * 0.5;
            for (dx, dy) in dirs {
                self.draw(s, x + dx * inner, y + dy * inner, size, outline);
            }
        }
        self.draw(s, x, y, size, c);
    }

    pub fn center_outlined(&self, s: &str, cx: f32, y: f32, size: f32, c: Color, outline: Color) {
        self.outlined(s, cx - self.width(s, size) / 2.0, y, size, c, outline);
    }
}

pub const SOUNDS: [&str; 9] = ["move", "confirm", "swing", "hit", "special", "wrong", "ko", "vs", "start"];

/// Short sound effects from `assets/audio`; missing files stay silent.
pub struct Sfx {
    sounds: Vec<(&'static str, ffi::Sound)>,
}

impl Sfx {
    pub fn load(dir: &Path) -> Sfx {
        let mut sounds = Vec::new();
        if !unsafe { ffi::IsAudioDeviceReady() } {
            return Sfx { sounds };
        }
        for name in SOUNDS {
            let p = dir.join("assets/audio").join(format!("{name}.wav"));
            if p.is_file() {
                sounds.push((name, unsafe { ffi::LoadSound(cstr(&p.to_string_lossy()).as_ptr()) }));
            }
        }
        Sfx { sounds }
    }

    pub fn play(&self, name: &str) {
        if let Some((_, s)) = self.sounds.iter().find(|(n, _)| *n == name) {
            unsafe { ffi::PlaySound(*s) };
        }
    }
}
