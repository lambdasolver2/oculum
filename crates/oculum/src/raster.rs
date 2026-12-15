//! CPU rasterizers for perimetry maps, procedural scene art, optics diagrams and blur previews.
//! Output feeds Rune `Pixels` images and the scene compositor shader textures.

use oculum_optics::{OpticsEvaluation, RayTraceResult, SurfaceName};
use oculum_vision::{
    Eye, FieldMetrics, FieldModel, MonocularEye, evaluate_eye, evaluate_field, sample_field_bounds,
};
use rune::Pixels;

use crate::state::VisionScene;

pub const PERIM_W: usize = 320;
pub const PERIM_H: usize = 288;
pub const SCENE_W: usize = 320;
pub const SCENE_H: usize = 320;
pub const FIELD_N: usize = 224;
pub const DIAG_W: usize = 900;
pub const DIAG_H: usize = 380;
pub const BLUR_W: usize = 440;
pub const BLUR_H: usize = 300;

/* -------------------------------------------------------------------------- */
/* 5×7 bitmap font                                                            */
/* -------------------------------------------------------------------------- */

const fn glyph(ch: u8) -> [u8; 7] {
    match ch {
        b'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        b'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        b'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        b'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        b'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        b'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        b'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111],
        b'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        b'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100],
        b'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        b'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        b'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        b'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        b'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        b'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        b'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        b'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        b'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        b'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        b'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        b'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        b'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        b'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        b'0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        b'1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        b'3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        b'4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        b'5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        b'6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        b'7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        b'8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        b'9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        b'.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        b',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00100, 0b01000],
        b':' => [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000],
        b'-' | 0x80 => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        b'/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        b'\'' => [0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000],
        b'!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        b'?' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100],
        b'(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        b')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        b'%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        b'+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        b'=' => [0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000],
        b'<' => [0b00010, 0b00100, 0b01000, 0b10000, 0b01000, 0b00100, 0b00010],
        b'>' => [0b01000, 0b00100, 0b00010, 0b00001, 0b00010, 0b00100, 0b01000],
        0xb0 => [0b01100, 0b10010, 0b10010, 0b01100, 0b00000, 0b00000, 0b00000],
        0x81 => [0b00000, 0b00000, 0b01100, 0b01100, 0b00000, 0b00000, 0b00000],
        0xb7 => [0b00000, 0b01110, 0b01110, 0b01110, 0b01110, 0b01110, 0b00000],
        0x82 => [0b00000, 0b00100, 0b00010, 0b11111, 0b00010, 0b00100, 0b00000],
        0x83 => [0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000, 0b11111],
        0x84 => [0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b00000],
        b'_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
        _ => [0; 7],
    }
}

fn glyph_for(ch: char) -> [u8; 7] {
    match ch {
        '—' | '–' => glyph(0x80),
        '·' => glyph(0x81),
        '→' => glyph(0x82),
        '±' => glyph(0x83),
        '×' => glyph(0x84),
        '•' => glyph(0xb7),
        '−' => glyph(b'-'),
        '%' => glyph(b'%'),
        '°' => glyph(0xb0),
        c if c.is_ascii_alphanumeric() => glyph(c.to_ascii_uppercase() as u8),
        c if c.is_ascii() => glyph(c as u8),
        _ => glyph(b' '),
    }
}

pub fn text_width(s: &str, scale: i32) -> i32 {
    let n = s.chars().count() as i32;
    if n == 0 { 0 } else { n * 6 * scale - scale }
}

/* -------------------------------------------------------------------------- */
/* Canvas                                                                     */
/* -------------------------------------------------------------------------- */

#[derive(Clone)]
pub struct Canvas {
    /// Device-pixel size (logical size × `s`).
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
    /// Supersampling factor: drawing calls take logical coordinates and are rasterised at `s`×
    /// so diagrams stay crisp on HiDPI screens (`set`/`blend`/`add` stay in device pixels).
    pub s: i32,
}

#[derive(Clone, Copy)]
pub struct Rgb(pub f32, pub f32, pub f32);

impl Rgb {
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self(r, g, b)
    }
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self(
            self.0 + (other.0 - self.0) * t,
            self.1 + (other.1 - self.1) * t,
            self.2 + (other.2 - self.2) * t,
        )
    }
}

impl Canvas {
    pub fn new(w: usize, h: usize, bg: [u8; 3]) -> Self {
        Self::new_scaled(w, h, bg, 1)
    }

    /// Logical `w`×`h` canvas rasterised at `s`× resolution.
    pub fn new_scaled(w: usize, h: usize, bg: [u8; 3], s: i32) -> Self {
        let s = s.max(1);
        let (w, h) = (w * s as usize, h * s as usize);
        let mut px = vec![0_u8; w * h * 4];
        for i in 0..w * h {
            px[i * 4] = bg[0];
            px[i * 4 + 1] = bg[1];
            px[i * 4 + 2] = bg[2];
            px[i * 4 + 3] = 255;
        }
        Self { w: w as i32, h: h as i32, px, s }
    }

    /// Blend one *logical* pixel (an s×s block of device pixels).
    pub fn blend_l(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        for dy in 0..self.s {
            for dx in 0..self.s {
                self.blend(x * self.s + dx, y * self.s + dy, c, a);
            }
        }
    }

    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        self.px[i] = (c.0.clamp(0.0, 255.0)) as u8;
        self.px[i + 1] = (c.1.clamp(0.0, 255.0)) as u8;
        self.px[i + 2] = (c.2.clamp(0.0, 255.0)) as u8;
        self.px[i + 3] = 255;
    }

    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        let a = a.clamp(0.0, 1.0);
        let r = f32::from(self.px[i]) * (1.0 - a) + c.0 * a;
        let g = f32::from(self.px[i + 1]) * (1.0 - a) + c.1 * a;
        let b = f32::from(self.px[i + 2]) * (1.0 - a) + c.2 * a;
        self.px[i] = r.clamp(0.0, 255.0) as u8;
        self.px[i + 1] = g.clamp(0.0, 255.0) as u8;
        self.px[i + 2] = b.clamp(0.0, 255.0) as u8;
    }

    #[inline]
    pub fn add(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        self.px[i] = (f32::from(self.px[i]) + c.0 * a).clamp(0.0, 255.0) as u8;
        self.px[i + 1] = (f32::from(self.px[i + 1]) + c.1 * a).clamp(0.0, 255.0) as u8;
        self.px[i + 2] = (f32::from(self.px[i + 2]) + c.2 * a).clamp(0.0, 255.0) as u8;
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, a: f32) {
        let k = self.s;
        let (x, y, w, h) = (x * k, y * k, w * k, h * k);
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w);
        let y1 = (y + h).min(self.h);
        for yy in y0..y1 {
            for xx in x0..x1 {
                self.blend(xx, yy, c, a);
            }
        }
    }

    pub fn vgrad(&mut self, x: i32, y: i32, w: i32, h: i32, top: Rgb, bottom: Rgb) {
        for yy in y.max(0)..(y + h).min(self.h / self.s) {
            let t = (yy - y) as f32 / (h - 1).max(1) as f32;
            self.fill_rect(x, yy, w, 1, top.lerp(bottom, t), 1.0);
        }
    }

    pub fn vgrad_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, top: Rgb, bottom: Rgb, a0: f32, a1: f32) {
        for yy in y.max(0)..(y + h).min(self.h / self.s) {
            let t = (yy - y) as f32 / (h - 1).max(1) as f32;
            self.fill_rect(x, yy, w, 1, top.lerp(bottom, t), a0 + (a1 - a0) * t);
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32) {
        let k = self.s as f32;
        let (cx, cy, r) = (cx * k, cy * k, r * k);
        let x0 = (cx - r).floor() as i32;
        let x1 = (cx + r).ceil() as i32;
        let y0 = (cy - r).floor() as i32;
        let y1 = (cy + r).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                if d <= r + 0.3 {
                    let edge = (r + 0.3 - d).clamp(0.0, 1.0);
                    self.blend(x, y, c, a * edge);
                }
            }
        }
    }

    pub fn glow(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, power: f32, strength: f32) {
        let k = self.s as f32;
        let (cx, cy, r) = (cx * k, cy * k, r * k);
        let x0 = (cx - r).floor() as i32;
        let x1 = (cx + r).ceil() as i32;
        let y0 = (cy - r).floor() as i32;
        let y1 = (cy + r).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() / r;
                if d <= 1.0 {
                    let f = (1.0 - d).powf(power) * strength;
                    self.add(x, y, c, f);
                }
            }
        }
    }

    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, width: f32, a: f32) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = dx.hypot(dy);
        let steps = (len * 1.35 * self.s as f32).ceil().max(1.0) as i32;
        let r = (width / 2.0).max(0.45);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.circle(x0 + dx * t, y0 + dy * t, r, c, a);
        }
    }

    pub fn dashed_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, width: f32, a: f32, dash: f32, gap: f32) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = dx.hypot(dy);
        let mut d = 0.0;
        while d < len {
            let e = (d + dash).min(len);
            let t0 = d / len;
            let t1 = e / len;
            self.line(x0 + dx * t0, y0 + dy * t0, x0 + dx * t1, y0 + dy * t1, c, width, a);
            d += dash + gap;
        }
    }

    /// Draw uppercase bitmap text. `align`: 0 left, 1 center, 2 right. `y` is the top of the glyphs.
    pub fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, c: Rgb, a: f32, align: i32) {
        let w = text_width(s, scale);
        let mut cx = match align {
            1 => x - w / 2,
            2 => x - w,
            _ => x,
        } * self.s;
        let y = y * self.s;
        let scale = scale.max(1) * self.s;
        for ch in s.chars() {
            let rows = glyph_for(ch);
            for (ry, bits) in rows.iter().enumerate() {
                for col in 0..5 {
                    if (bits >> (4 - col)) & 1 != 0 {
                        let px0 = cx + col * scale;
                        let py0 = y + ry as i32 * scale;
                        for sy in 0..scale {
                            for sx in 0..scale {
                                self.blend(px0 + sx, py0 + sy, c, a);
                            }
                        }
                    }
                }
            }
            cx += 6 * scale;
        }
    }

    pub fn write_to(&self, px: &Pixels) {
        px.set(self.w as u32, self.h as u32, self.px.clone());
    }
}

/* -------------------------------------------------------------------------- */
/* Caches                                                                     */
/* -------------------------------------------------------------------------- */

pub struct Caches {
    pub perim_od: Pixels,
    pub perim_os: Pixels,
    pub scene_base: [Pixels; 4],
    pub scene_field: Pixels,
    pub metrics: Option<(FieldMetrics, FieldMetrics, FieldMetrics)>,
    pub optics_diagram: Pixels,
    pub optics_blur: Pixels,
    pub optics_snellen: Vec<u8>,
    pub flash_circuit: Pixels,
    pub flash_view: Pixels,
}

impl Caches {
    pub fn new() -> Self {
        let mut bases: Vec<Pixels> = Vec::new();
        for scene in VisionScene::ALL {
            bases.push(render_scene_base(scene));
        }
        let bases: [Pixels; 4] = bases.try_into().map_err(|_| ()).expect("four scene bases");
        Self {
            perim_od: Pixels::new(),
            perim_os: Pixels::new(),
            scene_base: bases,
            scene_field: Pixels::new(),
            metrics: None,
            optics_diagram: Pixels::new(),
            optics_blur: Pixels::new(),
            optics_snellen: make_snellen_base(),
            flash_circuit: Pixels::new(),
            flash_view: Pixels::new(),
        }
    }
}

/* -------------------------------------------------------------------------- */
/* Perimetry                                                                  */
/* -------------------------------------------------------------------------- */

pub fn render_perimetry(pixels: &Pixels, model: &FieldModel, eye: MonocularEye, t_sec: f64, _compact: bool) {
    // Rendered at 2x (and a 2x denser field grid) so scotoma edges stay crisp on HiDPI screens.
    let w = (PERIM_W * 2) as i32;
    let h = (PERIM_H * 2) as i32;
    let gw = 192usize;
    let gh = 172usize;
    let grid = sample_field_bounds(model, t_sec, gw, gh, 100.0, 90.0);
    let mut cv = Canvas::new(PERIM_W * 2, PERIM_H * 2, [6, 10, 17]);
    let pad = 36.0_f32;
    let s = ((w as f32 - 2.0 * pad) / 200.0).min((h as f32 - 2.0 * pad) / 180.0);
    let cx = w as f32 / 2.0;
    let cy = h as f32 / 2.0;

    // background radial gradient + field raster in one pass
    let bg_in = Rgb::new(12.0, 20.0, 32.0);
    let bg_out = Rgb::new(5.0, 8.0, 14.0);
    let def = Rgb::new(6.0, 9.0, 15.0);

    let bil = |arr: &[f32], gx: f32, gy: f32, default: f32| -> f32 {
        if gx < 0.0 || gy < 0.0 || gx > (gw - 1) as f32 || gy > (gh - 1) as f32 {
            return default;
        }
        let x0 = gx.floor() as usize;
        let y0 = gy.floor() as usize;
        let x1 = (x0 + 1).min(gw - 1);
        let y1 = (y0 + 1).min(gh - 1);
        let fx = gx - x0 as f32;
        let fy = gy - y0 as f32;
        let a = arr[y0 * gw + x0] * (1.0 - fx) + arr[y0 * gw + x1] * fx;
        let b = arr[y1 * gw + x0] * (1.0 - fx) + arr[y1 * gw + x1] * fx;
        a * (1.0 - fy) + b * fy
    };

    for py in 0..h {
        for px in 0..w {
            let bd = (((px as f32 - cx).powi(2) + (py as f32 - cy).powi(2)).sqrt()
                / (w.max(h) as f32 * 0.65))
                .clamp(0.0, 1.0);
            let mut c = bg_in.lerp(bg_out, bd);
            let fx = (px as f32 + 0.5 - cx) / s;
            let fy = -(py as f32 + 0.5 - cy) / s;
            if fx.abs() <= 100.0 && fy.abs() <= 90.0 {
                let gx = (fx + 100.0) / 200.0 * gw as f32 - 0.5;
                let gy = (90.0 - fy) / 180.0 * gh as f32 - 0.5;
                let b_u8 = |gx: f32, gy: f32| -> f32 {
                    if gx < 0.0 || gy < 0.0 || gx > (gw - 1) as f32 || gy > (gh - 1) as f32 {
                        return 0.0;
                    }
                    let x0 = gx.floor() as usize;
                    let y0 = gy.floor() as usize;
                    let x1 = (x0 + 1).min(gw - 1);
                    let y1 = (y0 + 1).min(gh - 1);
                    let fx = gx - x0 as f32;
                    let fy = gy - y0 as f32;
                    let a = f32::from(grid.in_field[y0 * gw + x0]) * (1.0 - fx) + f32::from(grid.in_field[y0 * gw + x1]) * fx;
                    let b = f32::from(grid.in_field[y1 * gw + x0]) * (1.0 - fx) + f32::from(grid.in_field[y1 * gw + x1]) * fx;
                    a * (1.0 - fy) + b * fy
                };
                let infl = b_u8(gx, gy);
                if infl > 0.02 {
                    let t = bil(&grid.transmission, gx, gy, 1.0).clamp(0.0, 1.0);
                    let glow = bil(&grid.glow, gx, gy, 0.0).clamp(0.0, 2.2);
                    let ecc = (fx.hypot(fy) / 92.0).min(1.0);
                    let vr = 236.0 - 28.0 * ecc;
                    let vg = 221.0 - 28.0 * ecc;
                    let vb = 192.0 - 34.0 * ecc;
                    let mut r = def.0 + (vr - def.0) * t;
                    let mut g = def.1 + (vg - def.1) * t;
                    let mut b = def.2 + (vb - def.2) * t;
                    if glow > 0.004 {
                        let add = glow.min(1.0);
                        r = (r + 255.0 * add * 0.95 + 40.0 * glow).min(255.0);
                        g = (g + 196.0 * add * 0.9 + 34.0 * glow).min(255.0);
                        b = (b + 96.0 * add * 0.8 + 18.0 * glow).min(255.0);
                    }
                    if t > 0.12 && t < 0.82 {
                        r = (r + 26.0 * (1.0 - (t - 0.45).abs() / 0.4)).min(255.0);
                    }
                    c = c.lerp(Rgb::new(r, g, b), infl.clamp(0.0, 1.0));
                }
            }
            cv.set(px, py, c);
        }
    }

    // polar grid
    let grid_col = Rgb::new(9.0, 14.0, 22.0);
    let max_r = 96.0_f32;
    for py in (cy - max_r * s - 2.0).max(0.0) as i32..=(cy + max_r * s + 2.0).min(h as f32 - 1.0) as i32 {
        for px in (cx - max_r * s - 2.0).max(0.0) as i32..=(cx + max_r * s + 2.0).min(w as f32 - 1.0) as i32 {
            let dx = px as f32 + 0.5 - cx;
            let dy = py as f32 + 0.5 - cy;
            let dist = dx.hypot(dy);
            let rdeg = dist / s;
            if rdeg > max_r {
                continue;
            }
            let mut alpha = 0.0_f32;
            for ring in [10.0_f32, 20.0, 30.0, 45.0, 60.0, 90.0] {
                let major = ring == 30.0 || ring == 60.0 || ring == 90.0;
                let half_w = if major { 0.62 } else { 0.42 } * 1.0;
                if (rdeg - ring).abs() < half_w {
                    alpha = alpha.max(if major { 0.42 } else { 0.22 });
                }
            }
            let deg = dy.atan2(dx).to_degrees();
            let nearest = (deg / 30.0).round() * 30.0;
            let diff = (deg - nearest).abs();
            let ang_w = (diff.to_radians().sin().abs()) * dist;
            let major = (nearest as i32).rem_euclid(90) == 0;
            if dist > 4.0 && ang_w < if major { 1.4 } else { 1.0 } {
                alpha = alpha.max(if major { 0.34 } else { 0.15 });
            }
            if alpha > 0.0 {
                cv.blend(px, py, grid_col, alpha);
            }
        }
    }

    // blind spot ring (dashed amber)
    let bs = oculum_vision::blind_spot_for(eye);
    let bx = cx + bs.x as f32 * s;
    let by = cy - bs.y as f32 * s;
    let brx = 3.5 * s;
    let bry = 4.6 * s;
    let amber = Rgb::new(246.0, 180.0, 91.0);
    for py in (by - bry - 2.0) as i32..=(by + bry + 2.0) as i32 {
        for px in (bx - brx - 2.0) as i32..=(bx + brx + 2.0) as i32 {
            let dx = (px as f32 + 0.5 - bx) / brx;
            let dy = (py as f32 + 0.5 - by) / bry;
            let q = dx.hypot(dy);
            let mean_r = (brx * bry).sqrt();
            let dd = (q - 1.0) * mean_r;
            if dd.abs() < 2.0 {
                let theta = dy.atan2(dx);
                let dash = ((theta / std::f32::consts::TAU * 22.0).rem_euclid(1.0)) > 0.42;
                if dash {
                    cv.blend(px, py, amber, 0.85 * (1.0 - dd.abs() * 0.18));
                }
            }
        }
    }

    // fixation crosshair
    let dark = Rgb::new(8.0, 12.0, 18.0);
    cv.line(cx - 18.0, cy, cx + 18.0, cy, dark, 2.8, 0.8);
    cv.line(cx, cy - 18.0, cx, cy + 18.0, dark, 2.8, 0.8);
    cv.circle(cx, cy, 4.8, Rgb::new(227.0, 93.0, 79.0), 1.0);

    // vignette
    for py in 0..h {
        for px in 0..w {
            let d = ((px as f32 - cx).powi(2) + (py as f32 - cy).powi(2)).sqrt() / (w.max(h) as f32 * 0.62);
            let v = 1.0 - 0.35 * ((d - 0.55) / 0.45).clamp(0.0, 1.0).powi(2);
            let i = ((py * w + px) * 4) as usize;
            let darken = v;
            cv.px[i] = (f32::from(cv.px[i]) * darken) as u8;
            cv.px[i + 1] = (f32::from(cv.px[i + 1]) * darken) as u8;
            cv.px[i + 2] = (f32::from(cv.px[i + 2]) * darken) as u8;
        }
    }

    // labels — note the temporal field is on the right for OD and on the left for OS.
    let label_c = Rgb::new(178.0, 194.0, 212.0);
    let dim_c = Rgb::new(120.0, 140.0, 160.0);
    cv.text("SUPERIOR", cx as i32, 10, 2, label_c, 0.72, 1);
    cv.text("INFERIOR", cx as i32, h - 24, 2, label_c, 0.72, 1);
    let left = if eye == MonocularEye::OD { "NASAL" } else { "TEMPORAL" };
    let right = if eye == MonocularEye::OD { "TEMPORAL" } else { "NASAL" };
    cv.text(left, 8, h - 36, 2, label_c, 0.70, 0);
    cv.text(right, w - 8, h - 36, 2, label_c, 0.70, 2);
    for deg in [-90i32, -60, -30, 30, 60, 90] {
        let tx = cx + deg as f32 * s;
        cv.text(&format!("{}°", deg.abs()), tx as i32, (cy - 20.0) as i32, 2, dim_c, 0.55, 1);
    }
    cv.text(eye.as_str(), 16, 12, 4, Rgb::new(246.0, 180.0, 91.0), 0.95, 0);
    cv.text("BLIND SPOT", bx as i32, (by - bry - 22.0) as i32, 2, amber, 0.78, 1);

    cv.write_to(pixels);
}

/* -------------------------------------------------------------------------- */
/* Scene field map (texture for first-person compositor)                      */
/* -------------------------------------------------------------------------- */

pub fn render_scene_field(
    pixels: &Pixels,
    od: &FieldModel,
    os: &FieldModel,
    eye: Eye,
    t_sec: f64,
    half_fov_deg: f64,
) {
    let n = FIELD_N;
    let fov = half_fov_deg.max(1.0);
    let mut out = vec![0_u8; n * n * 4];
    for py in 0..n {
        let fy = 1.0 - 2.0 * (py as f64 + 0.5) / n as f64;
        let y = fy * fov;
        for px in 0..n {
            let fx = 2.0 * (px as f64 + 0.5) / n as f64 - 1.0;
            let x = fx * fov;
            let s = evaluate_eye(eye, od, os, x, y, t_sec);
            let i = (py * n + px) * 4;
            out[i] = (s.transmission.clamp(0.0, 1.0) * 255.0).round() as u8;
            out[i + 1] = ((s.glow.clamp(0.0, 3.0) / 3.0) * 255.0).round() as u8;
            out[i + 2] = (s.distortion.clamp(0.0, 1.0) * 255.0).round() as u8;
            out[i + 3] = if s.in_field { 255 } else { 0 };
        }
    }
    pixels.set(n as u32, n as u32, out);
}

/* -------------------------------------------------------------------------- */
/* Procedural first-person scenes (320×320)                                   */
/* -------------------------------------------------------------------------- */

fn hash2(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

fn draw_wrapped(cv: &mut Canvas, text: &str, x: i32, y: i32, max_w: i32, line_h: i32, max_lines: i32, scale: i32, c: Rgb, a: f32) {
    let mut cy = y;
    let mut line = String::new();
    let mut count = 0;
    for word in text.split_whitespace() {
        let test = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if text_width(&test, scale) > max_w && !line.is_empty() {
            cv.text(&line, x, cy, scale, c, a, 0);
            cy += line_h;
            count += 1;
            if count >= max_lines {
                return;
            }
            line = word.to_string();
        } else {
            line = test;
        }
    }
    if !line.is_empty() && count < max_lines {
        cv.text(&line, x, cy, scale, c, a, 0);
    }
}

fn draw_amsler(cv: &mut Canvas) {
    let s = SCENE_W as i32;
    cv.fill_rect(0, 0, s, s, Rgb::new(242.0, 236.0, 223.0), 1.0);
    for y in 0..s {
        for x in 0..s {
            let n = hash2(x as u32, y as u32);
            if n > 0.86 {
                let a = 0.03 + (n - 0.86) * 0.25;
                cv.blend_l(x, y, Rgb::new(120.0, 108.0, 88.0), a);
            }
        }
    }
    let margin = (s as f32 * 0.075) as i32;
    let n = 20;
    let cell = (s - 2 * margin) as f32 / n as f32;
    let linec = Rgb::new(30.0, 34.0, 42.0);
    for i in 0..=n {
        let p = margin as f32 + i as f32 * cell;
        cv.line(margin as f32, p, (s - margin) as f32, p, linec, 1.15, 0.82);
        cv.line(p, margin as f32, p, (s - margin) as f32, linec, 1.15, 0.82);
    }
    let mid = s as f32 / 2.0;
    cv.line(margin as f32, mid, (s - margin) as f32, mid, Rgb::new(22.0, 25.0, 32.0), 1.8, 0.95);
    cv.line(mid, margin as f32, mid, (s - margin) as f32, Rgb::new(22.0, 25.0, 32.0), 1.8, 0.95);
    cv.glow(mid, mid, s as f32 * 0.03, Rgb::new(214.0, 54.0, 44.0), 2.0, 0.9);
    cv.circle(mid, mid, s as f32 * 0.010, Rgb::new(200.0, 57.0, 47.0), 1.0);
    cv.text("AMSLER-STYLE GRID · CENTRAL FIELD", margin, (margin as f32 * 0.72) as i32, 1, Rgb::new(52.0, 56.0, 64.0), 0.8, 0);
    cv.text("FIXATE THE RED DOT", s - margin, s - margin + 2, 1, Rgb::new(52.0, 56.0, 64.0), 0.8, 2);
}

fn draw_reading(cv: &mut Canvas) {
    let s = SCENE_W as i32;
    cv.fill_rect(0, 0, s, s, Rgb::new(245.0, 240.0, 228.0), 1.0);
    for y in 0..s {
        for x in 0..s {
            let n = hash2(x as u32 * 3 + 7, y as u32 + 11);
            if n > 0.9 {
                cv.blend_l(x, y, Rgb::new(120.0, 106.0, 84.0), 0.035);
            }
        }
    }
    let m = (s as f32 * 0.055) as i32;
    cv.line(m as f32, m as f32, (s - m) as f32, m as f32, Rgb::new(90.0, 76.0, 58.0), 1.0, 0.28);
    cv.line(m as f32, (s - m) as f32, (s - m) as f32, (s - m) as f32, Rgb::new(90.0, 76.0, 58.0), 1.0, 0.28);
    cv.line(m as f32, m as f32, m as f32, (s - m) as f32, Rgb::new(90.0, 76.0, 58.0), 1.0, 0.28);
    cv.line((s - m) as f32, m as f32, (s - m) as f32, (s - m) as f32, Rgb::new(90.0, 76.0, 58.0), 1.0, 0.28);
    let x = (s as f32 * 0.105) as i32;
    let width = (s as f32 * 0.79) as i32;
    cv.text("VISION LAB · READING CARD", x, (s as f32 * 0.095) as i32, 1, Rgb::new(150.0, 88.0, 40.0), 0.9, 0);
    cv.text("THE RETINA", x, (s as f32 * 0.145) as i32, 3, Rgb::new(21.0, 24.0, 30.0), 1.0, 0);
    cv.text("AT WORK", x, (s as f32 * 0.145) as i32 + 24, 3, Rgb::new(21.0, 24.0, 30.0), 1.0, 0);
    cv.fill_rect(x, (s as f32 * 0.295) as i32, (width as f32 * 0.30) as i32, 2, Rgb::new(180.0, 78.0, 30.0), 0.75);
    let body = "EVERY PHOTON CROSSES THE TEAR FILM CORNEA AQUEOUS LENS AND VITREOUS BEFORE IT REACHES A ROD OR CONE THE FOVEA PACKS CONES SO TIGHTLY THAT IT READS THESE WORDS WHILE THE OPTIC DISC HAS NO PHOTORECEPTORS AT ALL WHEN A TINY PATCH OF RETINA LOSES ITS BLOOD SUPPLY OR ITS PHOTORECEPTORS A FIXED DEAD PIXEL APPEARS IN THE FIELD INVISIBLE TO ROUTINE IMAGING YET IMPOSSIBLE TO IGNORE WHEN IT LANDS ON A LETTER";
    draw_wrapped(cv, body, x, (s as f32 * 0.335) as i32, width, 15, 12, 1, Rgb::new(27.0, 29.0, 34.0), 0.94);
    cv.text("A SCOTOMA IS SEEN ONLY BY THE PERSON WHO HAS IT", x, (s as f32 * 0.845) as i32, 1, Rgb::new(140.0, 80.0, 36.0), 0.9, 0);
    cv.text("OCULUM · 2026", x, (s as f32 * 0.90) as i32, 1, Rgb::new(70.0, 72.0, 78.0), 0.65, 0);
}

fn draw_night(cv: &mut Canvas) {
    let s = SCENE_W as i32;
    let horizon = (s as f32 * 0.66) as i32;
    cv.vgrad(0, 0, s, horizon, Rgb::new(3.0, 6.0, 17.0), Rgb::new(18.0, 33.0, 59.0));
    for i in 0..90u32 {
        let x = (hash2(i, 1) * s as f32) as i32;
        let y = (hash2(i, 2) * s as f32 * 0.35) as i32;
        let a = 0.12 + hash2(i, 3) * 0.4;
        cv.blend_l(x, y, Rgb::new(220.0, 232.0, 255.0), a);
    }
    let buildings: [(f32, f32, f32, f32); 7] = [
        (0.02, 0.38, 0.13, 0.34),
        (0.16, 0.31, 0.11, 0.41),
        (0.29, 0.42, 0.10, 0.30),
        (0.42, 0.26, 0.14, 0.46),
        (0.58, 0.39, 0.12, 0.33),
        (0.72, 0.30, 0.10, 0.42),
        (0.84, 0.40, 0.14, 0.32),
    ];
    let sf = s as f32;
    for (bi, &(bx, by, bw, bh)) in buildings.iter().enumerate() {
        let x0 = (sf * bx) as i32;
        let y0 = (sf * by) as i32;
        let w0 = (sf * bw) as i32;
        let h0 = (sf * bh) as i32;
        cv.fill_rect(x0, y0, w0, h0, Rgb::new(5.0, 9.0, 18.0), 1.0);
        let cols = (bw * 26.0).round().max(2.0) as i32;
        let rows = (bh * 32.0).round().max(3.0) as i32;
        for r in 0..rows {
            for c in 0..cols {
                let hsel = hash2(bi as u32 * 97 + (r * 17 + c * 31) as u32, 5);
                let hcol = hash2(bi as u32 * 41 + r as u32, c as u32 + 3);
                if hsel < 0.42 {
                    continue;
                }
                let wx = x0 as f32 + (c as f32 + 0.35) * (w0 as f32 / cols as f32);
                let wy = y0 as f32 + (r as f32 + 0.40) * (h0 as f32 / rows as f32);
                let ww = (w0 as f32 / cols as f32) * 0.42;
                let wh = (h0 as f32 / rows as f32) * 0.42;
                let col = if hcol > 0.4 { Rgb::new(255.0, 199.0, 109.0) } else { Rgb::new(140.0, 205.0, 255.0) };
                cv.fill_rect(wx as i32, wy as i32, ww.max(1.0) as i32, wh.max(1.0) as i32, col, 0.85);
            }
        }
    }
    // Neon sign with glow halo.
    let neon = Rgb::new(255.0, 120.0, 190.0);
    let nx = s / 2;
    let ny = (sf * 0.44) as i32;
    cv.text("OCULUM", nx + 2, ny + 2, 3, Rgb::new(0.0, 0.0, 0.0), 0.6, 1);
    for dx in [-2, -1, 0, 1, 2] {
        for dy in [-2, -1, 0, 1, 2] {
            cv.text("OCULUM", nx + dx, ny + dy, 3, neon, 0.10, 1);
        }
    }
    cv.text("OCULUM", nx, ny, 3, Rgb::new(255.0, 170.0, 215.0), 1.0, 1);
    cv.text("24 HR · VISION", nx, (sf * 0.505) as i32, 1, Rgb::new(120.0, 225.0, 255.0), 0.9, 1);
    // wet road
    cv.vgrad(0, horizon, s, s - horizon, Rgb::new(10.0, 15.0, 26.0), Rgb::new(5.0, 8.0, 15.0));
    for i in 0..5 {
        let y = (sf * (0.72 + i as f32 * 0.055)) as i32;
        let w = (sf * (0.07 + i as f32 * 0.03)) as i32;
        cv.fill_rect(s / 2 - w / 2, y, w, 3, Rgb::new(230.0, 225.0, 200.0), 0.35);
    }
    // street lamps
    for lx in [0.16_f32, 0.5, 0.84] {
        let x = sf * lx;
        let y = sf * if (lx - 0.5).abs() < 0.01 { 0.58 } else { 0.61 };
        cv.glow(x, y, sf * 0.10, Rgb::new(255.0, 200.0, 110.0), 2.2, 0.9);
        cv.circle(x, y, sf * 0.013, Rgb::new(255.0, 244.0, 214.0), 1.0);
        cv.fill_rect(x as i32 - 1, y as i32, 2, (sf * 0.18) as i32, Rgb::new(4.0, 7.0, 13.0), 0.9);
        cv.glow(x, sf * 0.87, sf * 0.05, Rgb::new(255.0, 190.0, 110.0), 1.4, 0.24);
        // vertical reflection smear
        for k in 0..24 {
            let yy = y as i32 + 4 + k * ((sf * 0.28) / 24.0) as i32;
            cv.fill_rect(x as i32 - (3 + k / 8), yy, 6 + k / 4, 2, Rgb::new(255.0, 200.0, 130.0), 0.05);
        }
    }
    // car lights
    for &(cx, cy, r, g, b) in &[
        (0.37_f32, 0.80_f32, 255.0_f32, 60.0_f32, 60.0_f32),
        (0.40, 0.80, 255.0, 60.0, 60.0),
        (0.66, 0.84, 255.0, 246.0, 220.0),
        (0.69, 0.84, 255.0, 246.0, 220.0),
    ] {
        cv.glow(sf * cx, sf * cy, sf * 0.055, Rgb::new(r, g, b), 2.0, 0.8);
        cv.circle(sf * cx, sf * cy, sf * 0.012, Rgb::new(r, g, b), 0.95);
    }
    // horizon haze
    cv.vgrad_alpha(0, (sf * 0.5) as i32, s, (sf * 0.22) as i32, Rgb::new(70.0, 110.0, 170.0), Rgb::new(70.0, 110.0, 170.0), 0.0, 0.0);
    for y in (sf * 0.52) as i32..(sf * 0.7) as i32 {
        let t = (y as f32 - sf * 0.52) / (sf * 0.18);
        let a = if t < 0.6 { t / 0.6 * 0.16 } else { (1.0 - (t - 0.6) / 0.4) * 0.16 };
        cv.fill_rect(0, y, s, 1, Rgb::new(70.0, 110.0, 170.0), a.max(0.0));
    }
}

fn draw_snellen_scene(cv: &mut Canvas) {
    let s = SCENE_W as i32;
    cv.fill_rect(0, 0, s, s, Rgb::new(244.0, 239.0, 226.0), 1.0);
    let m = (s as f32 * 0.05) as i32;
    let border = Rgb::new(40.0, 42.0, 48.0);
    cv.line(m as f32, m as f32, (s - m) as f32, m as f32, border, 1.0, 0.25);
    cv.line(m as f32, (s - m) as f32, (s - m) as f32, (s - m) as f32, border, 1.0, 0.25);
    cv.line(m as f32, m as f32, m as f32, (s - m) as f32, border, 1.0, 0.25);
    cv.line((s - m) as f32, m as f32, (s - m) as f32, (s - m) as f32, border, 1.0, 0.25);
    cv.text("SNELLEN · ILLUSTRATIVE", s / 2, (s as f32 * 0.075) as i32, 1, Rgb::new(18.0, 21.0, 27.0), 0.95, 1);
    let rows: [(&str, i32); 8] = [
        ("E", 7),
        ("F P", 5),
        ("T O Z", 4),
        ("L P E D", 3),
        ("P E C F D", 2),
        ("E D F C Z P", 2),
        ("F E L O P Z D", 1),
        ("D E F P O T E C", 1),
    ];
    let mut y = (s as f32 * 0.16) as i32;
    for (letters, scale) in rows {
        cv.text(letters, s / 2, y, scale, Rgb::new(16.0, 18.0, 24.0), 0.98, 1);
        y += (7 * scale + 8).max(11);
    }
    cv.text("20/200 → 20/20", s / 2, (s as f32 * 0.905) as i32, 1, Rgb::new(45.0, 48.0, 55.0), 0.65, 1);
}

fn render_scene_base(scene: VisionScene) -> Pixels {
    // Rasterised at 2x so the first-person scene stays sharp when composited full-size.
    let mut cv = Canvas::new_scaled(SCENE_W, SCENE_H, [8, 10, 16], 2);
    match scene {
        VisionScene::Amsler => draw_amsler(&mut cv),
        VisionScene::Reading => draw_reading(&mut cv),
        VisionScene::Night => draw_night(&mut cv),
        VisionScene::Snellen => draw_snellen_scene(&mut cv),
    }
    let px = Pixels::new();
    px.set(cv.w as u32, cv.h as u32, cv.px);
    px
}

/* -------------------------------------------------------------------------- */
/* Optics: ray diagram and blur preview                                       */
/* -------------------------------------------------------------------------- */

pub fn render_optics_diagram(pixels: &Pixels, trace: &RayTraceResult) {
    let w = DIAG_W as f32;
    let h = DIAG_H as f32;
    let mut cv = Canvas::new(DIAG_W, DIAG_H, [6, 10, 17]);
    cv.vgrad(0, 0, DIAG_W as i32, DIAG_H as i32, Rgb::new(8.0, 13.0, 22.0), Rgb::new(5.0, 8.0, 14.0));

    let z_min = -2.5_f64;
    let z_max = 27.5_f64.max(trace.retina_z + 2.5);
    let s = ((w - 170.0) / (z_max - z_min) as f32).min((h - 76.0) / 14.5) as f64;
    let ox = 84.0 - z_min * s;
    let oy = h * 0.52;
    let mapx = |z: f64| -> f32 { (ox + z * s) as f32 };
    let mapy = |x: f64| -> f32 { (oy - x as f32 * s as f32) as f32 };

    // mm grid
    let gc = Rgb::new(150.0, 170.0, 196.0);
    for z in (0..=27).step_by(3) {
        let px = mapx(f64::from(z));
        cv.line(px, mapy(-7.2), px, mapy(7.2), gc, 1.0, 0.10);
        cv.text(&format!("{z}"), px as i32, DIAG_H as i32 - 28, 1, gc, 0.45, 1);
    }
    // optical axis dashed
    cv.dashed_line(mapx(-2.0), mapy(0.0), mapx(z_max), mapy(0.0), gc, 1.0, 0.30, 6.0, 6.0);
    cv.text("MM ALONG OPTICAL AXIS (Z FROM CORNEAL APEX)", mapx(0.0) as i32, DIAG_H as i32 - 14, 1, gc, 0.42, 0);

    // helper to get arc by name
    let arc_of = |name: SurfaceName| -> Vec<(f64, f64)> {
        trace
            .arcs
            .iter()
            .find(|a| a.surface.name == name)
            .map(|a| a.arc.iter().map(|p| (p.x, p.z)).collect())
            .unwrap_or_default()
    };
    let ca = arc_of(SurfaceName::CorneaAnterior);
    let cp = arc_of(SurfaceName::CorneaPosterior);
    let la = arc_of(SurfaceName::LensAnterior);
    let lp = arc_of(SurfaceName::LensPosterior);

    // fills between paired arcs (radial x -> horizontal z span)
    let fill_pair = |cv: &mut Canvas, a: &[(f64, f64)], b: &[(f64, f64)], col: Rgb, alpha: f32| {
        if a.len() != b.len() || a.is_empty() {
            return;
        }
        for i in 0..a.len() {
            let y = mapy(a[i].0);
            let z0 = mapx(a[i].1).min(mapx(b[i].1));
            let z1 = mapx(a[i].1).max(mapx(b[i].1));
            cv.fill_rect(z0 as i32, y as i32, (z1 - z0).max(1.0) as i32, 1, col, alpha);
        }
    };
    fill_pair(&mut cv, &ca, &cp, Rgb::new(112.0, 196.0, 232.0), 0.16);
    fill_pair(&mut cv, &la, &lp, Rgb::new(126.0, 190.0, 238.0), 0.13);

    let stroke_arc = |cv: &mut Canvas, pts: &[(f64, f64)], col: Rgb, width: f32, alpha: f32| {
        for pair in pts.windows(2) {
            cv.line(mapx(pair[0].1), mapy(pair[0].0), mapx(pair[1].1), mapy(pair[1].0), col, width, alpha);
        }
    };
    stroke_arc(&mut cv, &ca, Rgb::new(146.0, 225.0, 255.0), 2.2, 0.95);
    stroke_arc(&mut cv, &cp, Rgb::new(146.0, 225.0, 255.0), 1.3, 0.50);
    stroke_arc(&mut cv, &la, Rgb::new(190.0, 225.0, 255.0), 2.0, 0.9);
    stroke_arc(&mut cv, &lp, Rgb::new(190.0, 225.0, 255.0), 2.0, 0.75);

    // retina plane
    let rx = mapx(trace.retina_z);
    let pink = Rgb::new(255.0, 142.0, 142.0);
    cv.line(rx, mapy(-8.2), rx, mapy(8.2), pink, 3.0, 0.9);
    for k in 0..14 {
        let yy = mapy(-8.0 + f64::from(k) * 1.23);
        cv.line(rx, yy, rx + 10.0, yy, pink, 1.0, 0.28);
    }

    // rays
    for (idx, ray) in trace.rays.iter().enumerate() {
        if ray.error.is_some() {
            continue;
        }
        let edge = idx == 0 || idx + 1 == trace.rays.len();
        let col = if edge { Rgb::new(255.0, 190.0, 100.0) } else { Rgb::new(120.0, 224.0, 235.0) };
        let width = if edge { 1.4 } else { 1.0 };
        let alpha = if edge { 0.9 } else { 0.62 };
        for pair in ray.points.windows(2) {
            cv.line(mapx(pair[0].z), mapy(pair[0].x), mapx(pair[1].z), mapy(pair[1].x), col, width, alpha);
        }
    }

    // focus marker
    let fz = trace.paraxial_focus_z;
    if fz.is_finite() && fz > -2.0 && fz < z_max - 0.5 {
        let fx = mapx(fz);
        let fy = mapy(0.0);
        cv.circle(fx, fy, 4.2, Rgb::new(255.0, 229.0, 168.0), 1.0);
        cv.line(fx, fy - 12.0, fx, fy + 12.0, Rgb::new(255.0, 229.0, 168.0), 1.0, 0.55);
        cv.text("FOCUS", fx as i32, (fy - 26.0) as i32, 2, Rgb::new(255.0, 229.0, 168.0), 0.95, 1);
    }

    // retinal blur bracket
    let max_spot = trace
        .rays
        .iter()
        .filter(|r| r.error.is_none() && r.x_at_retina.is_finite())
        .map(|r| r.x_at_retina.abs())
        .fold(0.0_f64, f64::max);
    if max_spot > 0.02 {
        let x = rx + 16.0;
        let orange = Rgb::new(255.0, 157.0, 107.0);
        cv.line(x, mapy(-max_spot), x, mapy(max_spot), orange, 2.0, 0.95);
        cv.line(x - 5.0, mapy(-max_spot), x + 5.0, mapy(-max_spot), orange, 2.0, 0.95);
        cv.line(x - 5.0, mapy(max_spot), x + 5.0, mapy(max_spot), orange, 2.0, 0.95);
        cv.text(&format!("BLUR ±{max_spot:.2} MM"), (x + 10.0) as i32, (mapy(0.0) - 8.0) as i32, 2, Rgb::new(255.0, 180.0, 138.0), 0.95, 0);
    }

    // labels
    let cyan = Rgb::new(190.0, 232.0, 248.0);
    cv.text("CORNEA", (mapx(0.1) - 18.0) as i32, (mapy(5.2) - 22.0) as i32, 2, cyan, 0.92, 1);
    cv.text("LENS", mapx(5.4) as i32, (mapy(5.2) - 22.0) as i32, 2, cyan, 0.92, 1);
    cv.text("RETINA", rx as i32, 12, 2, Rgb::new(255.0, 170.0, 170.0), 0.95, 1);
    cv.text(&format!("AXIAL LENGTH {:.1} MM", trace.retina_z), rx as i32, DIAG_H as i32 - 24, 1, gc, 0.62, 0);
    let defocus = trace.defocus_mm;
    let (verdict, col) = if defocus.abs() < 0.45 {
        ("FOCUS ON RETINA · EMMETROPIC", Rgb::new(79.0, 209.0, 197.0))
    } else if defocus > 0.0 {
        ("FOCUS IN FRONT OF RETINA · MYOPIC", Rgb::new(255.0, 184.0, 107.0))
    } else {
        ("FOCUS BEHIND RETINA · HYPEROPIC", Rgb::new(196.0, 161.0, 255.0))
    };
    cv.text(verdict, 20, 16, 2, col, 1.0, 0);

    // vignette
    for y in 0..DIAG_H as i32 {
        for x in 0..DIAG_W as i32 {
            let dx = (x as f32 - w / 2.0) / (w * 0.72);
            let dy = (y as f32 - h / 2.0) / (h * 0.78);
            let d = (dx * dx + dy * dy).sqrt();
            let v = 1.0 - 0.34 * ((d - 0.55) / 0.45).clamp(0.0, 1.0).powi(2);
            let i = ((y * DIAG_W as i32 + x) * 4) as usize;
            cv.px[i] = (f32::from(cv.px[i]) * v) as u8;
            cv.px[i + 1] = (f32::from(cv.px[i + 1]) * v) as u8;
            cv.px[i + 2] = (f32::from(cv.px[i + 2]) * v) as u8;
        }
    }
    cv.write_to(pixels);
}

pub fn make_snellen_base() -> Vec<u8> {
    let mut cv = Canvas::new(BLUR_W, BLUR_H, [244, 239, 226]);
    cv.fill_rect(0, 0, BLUR_W as i32, BLUR_H as i32, Rgb::new(244.0, 239.0, 226.0), 1.0);
    cv.text("DISTANCE ACUITY TARGET", BLUR_W as i32 / 2, 12, 2, Rgb::new(19.0, 22.0, 28.0), 0.98, 1);
    let rows: [(&str, i32); 7] = [
        ("E", 5),
        ("F P", 4),
        ("T O Z", 3),
        ("L P E D", 2),
        ("P E C F D", 2),
        ("E D F C Z P", 1),
        ("F E L O P Z D", 1),
    ];
    let mut y = 48;
    for (letters, scale) in rows {
        cv.text(letters, BLUR_W as i32 / 2, y, scale, Rgb::new(17.0, 20.0, 26.0), 0.98, 1);
        y += 7 * scale + 13;
    }
    cv.text("20/200 → 20/20 ILLUSTRATIVE", BLUR_W as i32 / 2, BLUR_H as i32 - 14, 1, Rgb::new(65.0, 70.0, 78.0), 0.6, 1);
    cv.px
}

fn box_blur(src: &[u8], w: usize, h: usize, radius: usize) -> Vec<u8> {
    let r = radius.min(32).min(w.min(h).saturating_sub(1) / 2);
    if r == 0 {
        return src.to_vec();
    }
    let mut tmp = vec![0_u8; w * h * 4];
    let mut out = vec![0_u8; w * h * 4];
    let win = (2 * r + 1) as f32;
    for y in 0..h {
        for c in 0..3 {
            let at = |x: usize| f32::from(src[(y * w + x.min(w - 1)) * 4 + c]);
            let mut sum = 0.0_f32;
            for k in 0..=2 * r {
                let x = k as isize - r as isize;
                sum += at(x.clamp(0, (w - 1) as isize) as usize);
            }
            for x in 0..w {
                tmp[(y * w + x) * 4 + c] = (sum / win).round().clamp(0.0, 255.0) as u8;
                let add = (x + r + 1).min(w - 1);
                let rem = x.saturating_sub(r);
                sum += at(add) - at(rem);
            }
        }
        for x in 0..w {
            tmp[(y * w + x) * 4 + 3] = 255;
        }
    }
    for x in 0..w {
        for c in 0..3 {
            let at = |y: usize| f32::from(tmp[(y.min(h - 1) * w + x) * 4 + c]);
            let mut sum = 0.0_f32;
            for k in 0..=2 * r {
                let y = k as isize - r as isize;
                sum += at(y.clamp(0, (h - 1) as isize) as usize);
            }
            for y in 0..h {
                out[(y * w + x) * 4 + c] = (sum / win).round().clamp(0.0, 255.0) as u8;
                let add = (y + r + 1).min(h - 1);
                let rem = y.saturating_sub(r);
                sum += at(add) - at(rem);
            }
        }
        for y in 0..h {
            out[(y * w + x) * 4 + 3] = 255;
        }
    }
    out
}

pub fn render_blur_preview(pixels: &Pixels, base_snellen: &[u8], ev: &OpticsEvaluation) {
    let sigma = (ev.blur_arcmin * 0.42).clamp(0.0, 22.0);
    let r = (sigma * 1.15).round() as usize;
    let blurred = if r >= 1 {
        let once = box_blur(base_snellen, BLUR_W, BLUR_H, r);
        box_blur(&once, BLUR_W, BLUR_H, (r * 3) / 4)
    } else {
        base_snellen.to_vec()
    };
    let mut out = blurred;
    // subtle vignette + border
    for y in 0..BLUR_H as i32 {
        for x in 0..BLUR_W as i32 {
            let dx = (x as f32 - BLUR_W as f32 / 2.0) / (BLUR_W as f32 / 2.0);
            let dy = (y as f32 - BLUR_H as f32 / 2.0) / (BLUR_H as f32 / 2.0);
            let d = (dx * dx + dy * dy).sqrt();
            let v = 1.0 - 0.16 * ((d - 0.55) / 0.45).clamp(0.0, 1.0).powi(2);
            let i = ((y * BLUR_W as i32 + x) * 4) as usize;
            out[i] = (f32::from(out[i]) * v) as u8;
            out[i + 1] = (f32::from(out[i + 1]) * v) as u8;
            out[i + 2] = (f32::from(out[i + 2]) * v) as u8;
        }
    }
    pixels.set(BLUR_W as u32, BLUR_H as u32, out);
}

/// Helper used by tests: evaluate a single field sample in the same coordinates as the scene map.
pub fn sample_scene_point(od: &FieldModel, os: &FieldModel, eye: Eye, x_deg: f64, y_deg: f64, t: f64) -> f64 {
    let _ = evaluate_field(od, x_deg, y_deg, t);
    evaluate_eye(eye, od, os, x_deg, y_deg, t).transmission
}


/* -------------------------------------------------------------------------- */
/* Flash-pathophysiology simulation (Flashes tab)                             */
/* -------------------------------------------------------------------------- */

pub const FLASH_W: usize = 600;
pub const FLASH_H: usize = 272;
pub const FLASH_VIEW_W: usize = 380;
pub const FLASH_VIEW_H: usize = 232;

fn c8(r: u8, g: u8, b: u8) -> Rgb {
    Rgb(f32::from(r), f32::from(g), f32::from(b))
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Anatomical/pathophysiological circuit: eye -> optic nerve -> chiasm -> LGN -> V1, animated with
/// the selected flash mechanism and phase (0..1). Output is a 600x272 RGB image.
pub fn render_flash_circuit(pixels: &Pixels, mech: usize, t: f32) {
    let w = FLASH_W as i32;
    let h = FLASH_H as i32;
    let bg_top = c8(13, 20, 29);
    let bg_bot = c8(9, 14, 21);
    let mut cv = Canvas::new_scaled(FLASH_W, FLASH_H, [11, 16, 24], 2);
    cv.vgrad(0, 0, w, h, bg_top, bg_bot);
    let t = t.clamp(0.0, 1.0);
    let info = oculum_core::flash_mechanism(mech);
    let accent = match info.domain {
        oculum_core::DdxDomain::BloodVascular => c8(214, 86, 70),
        oculum_core::DdxDomain::CorticalMechanical => c8(155, 112, 240),
        _ => c8(80, 170, 220),
    };
    let gold = c8(255, 204, 112);
    let pulse = (t * std::f32::consts::TAU).sin().abs();
    // Stage envelope: vasospasm flares and resolves; CSD wave spreads; traction is a brief pulse; TIA is persistent.
    let (env, wave_r, intensity) = match info.id {
        "vasospasm" => {
            let e = if t < 0.18 {
                ease(t / 0.18)
            } else if t < 0.62 {
                1.0
            } else {
                1.0 - ease((t - 0.62) / 0.38)
            };
            (e, 0.0, e)
        }
        "cortical-csd" => {
            let e = ease((t / 0.10).clamp(0.0, 1.0)) * (1.0 - ease(((t - 0.82) / 0.18).clamp(0.0, 1.0)));
            (e, 12.0 + 40.0 * ease(t), e)
        }
        "vitreoretinal" => {
            let e = (1.0 - (t / 0.38).clamp(0.0, 1.0)).powf(2.0);
            (e, 0.0, e)
        }
        _ => (1.0, 70.0, 0.85),
    };

    // ---- Panel labels (top strip) -----------------------------------------
    let label_gray = c8(148, 164, 181);
    let dim = c8(80, 95, 112);
    cv.text("HOW A FLASH IS BORN", 18, 12, 2, c8(224, 233, 242), 1.0, 0);
    cv.text(info.short, 18, 31, 1, accent, 1.0, 0);

    // ---- Eye / retina on the left -----------------------------------------
    let ex = 98.0_f32;
    let ey = 156.0_f32;
    let er = 60.0_f32;
    cv.circle(ex, ey, er + 6.0, c8(35, 46, 60), 0.8);
    cv.circle(ex, ey, er, c8(226, 219, 205), 1.0); // sclera
    cv.circle(ex, ey, er - 6.0, c8(176, 70, 48), 0.96); // retina / choroid interior
    cv.circle(ex, ey, er - 16.0, c8(205, 128, 72), 0.55);
    // optic disc (nasal side) and fovea
    cv.circle(ex - 27.0, ey + 3.0, 8.0, c8(246, 216, 160), 0.95);
    cv.circle(ex + 8.0, ey, 6.0, c8(110, 44, 28), 0.9);
    cv.text("EYE", (ex - 16.0) as i32, (ey + 34.0) as i32, 1, dim, 0.9, 0);

    // Vessel arcade + active mechanism overlay inside the eye
    let vessel = c8(150, 36, 30);
    match info.id {
        "vasospasm" | "occipital-tia" => {
            // Branch retinal artery with a focal constriction (vasospasm) highlighted in gold/red.
            let a = (ex - 26.0, ey + 3.0);
            let b = (ex + 16.0, ey - 34.0);
            let c = (ex + 42.0, ey - 16.0);
            if info.id == "vasospasm" && env > 0.05 {
                let spasm = 1.0 - 0.65 * intensity;
                let mx = a.0 + (b.0 - a.0) * 0.45;
                let my = a.1 + (b.1 - a.1) * 0.45;
                cv.line(a.0, a.1, mx, my, vessel, 4.0, 0.95);
                cv.line(mx, my, mx + (b.0 - mx) * spasm, my + (b.1 - my) * spasm, gold, 4.5, 0.95);
                cv.line(mx + (b.0 - mx) * spasm, my + (b.1 - my) * spasm, b.0, b.1, vessel, 4.0, 0.95);
                cv.line(b.0, b.1, c.0, c.1, vessel, 3.0, 0.9);
                // ischaemic sector glow + shimmer sparks
                cv.glow(mx + 12.0, my - 12.0, 40.0 + 8.0 * pulse, gold, 1.8, 0.55 * intensity);
                cv.glow(b.0 + 4.0, b.1 + 8.0, 26.0, c8(255, 236, 190), 2.0, 0.6 * intensity);
                for k in 0..7 {
                    let a = (k as f32 * 1.71 + t * 9.0) * 1.0;
                    let rr = 18.0 + 14.0 * ((k as f32 * 0.77 + t * 5.0).sin().abs());
                    let sx = mx + 10.0 + rr * a.cos();
                    let sy = my - 10.0 + rr * a.sin();
                    cv.glow(sx, sy, 7.0, c8(255, 240, 200), 2.4, 0.85 * intensity);
                }
                cv.circle(mx + 14.0, my - 14.0, 16.0 + 5.0 * pulse, c8(11, 16, 24), 0.42 * intensity);
            } else {
                cv.line(a.0, a.1, b.0, b.1, vessel, 4.0, 0.95);
                cv.line(b.0, b.1, c.0, c.1, vessel, 3.0, 0.9);
                if info.id == "occipital-tia" {
                    cv.text("RETINA NORMAL", 50, 238, 1, dim, 0.95, 0);
                } else {
                    cv.text("SPASM RESOLVED", 50, 238, 1, dim, 0.95, 0);
                }
            }
            cv.text("RETINAL ARTERY", 18, 56, 1, if info.id == "vasospasm" && env > 0.05 { gold } else { label_gray }, 0.95, 0);
        }
        "vitreoretinal" => {
            // brief mechanical arc flash at the superior-temporal periphery
            let fx = ex + 26.0;
            let fy = ey - er + 12.0;
            cv.line(fx - 16.0, fy + 10.0, fx + 10.0, fy - 4.0, c8(255, 236, 180), 3.0, 0.45 + 0.55 * intensity);
            cv.glow(fx, fy, 34.0, c8(255, 228, 160), 1.8, 0.85 * intensity);
            for k in 0..5 {
                let a = -0.9 + k as f32 * 0.42;
                cv.line(fx + a.cos() * 8.0, fy + a.sin() * 8.0, fx + a.cos() * 24.0, fy + a.sin() * 24.0, c8(255, 244, 210), 2.0, 0.8 * intensity);
            }
            cv.text("VITREOUS PULL", 18, 56, 1, gold, 0.95, 0);
        }
        _ => {
            cv.text("RETINA NORMAL", 18, 56, 1, label_gray, 0.95, 0);
            cv.text("NO RETINAL SIGNAL", 42, 238, 1, dim, 0.95, 0);
        }
    }

    // ---- Pathway: optic nerve -> chiasm -> LGN -> V1 -----------------------
    let nerve = c8(206, 184, 150);
    let active = if matches!(info.id, "vasospasm" | "vitreoretinal") { accent.lerp(gold, 0.35) } else { accent };
    let _ = pulse;
    let eye_out = (ex + er + 2.0, ey - 14.0);
    let chiasm = (262.0_f32, 142.0_f32);
    let lgn_l = (322.0_f32, 112.0_f32);
    let lgn_r = (322.0_f32, 176.0_f32);
    let v1_l = (474.0_f32, 92.0_f32);
    let v1_r = (474.0_f32, 194.0_f32);
    // Companion eye input (dim; this schematic starts from the affected eye)
    cv.dashed_line(226.0, 82.0, chiasm.0, chiasm.1, nerve, 2.5, 0.23, 6.0, 5.0);
    // Active optic nerve
    cv.line(eye_out.0, eye_out.1, chiasm.0, chiasm.1, if matches!(info.id, "vasospasm" | "vitreoretinal") { active } else { nerve }, 5.0, 0.92);
    if matches!(info.id, "vasospasm" | "vitreoretinal") && intensity > 0.05 {
        // travelling spike along the optic nerve
        let k = (t * 3.0).fract();
        let sx = eye_out.0 + (chiasm.0 - eye_out.0) * k;
        let sy = eye_out.1 + (chiasm.1 - eye_out.1) * k;
        cv.glow(sx, sy, 16.0, gold, 2.0, 0.9 * intensity);
    }
    // chiasm -> LGN -> V1 (both hemispheres; active tracing depending on mechanism)
    let cortical_active = matches!(info.id, "cortical-csd" | "occipital-tia");
    let trace_a = if cortical_active { accent } else { nerve };
    let trace_b = if cortical_active { nerve } else if intensity > 0.08 { active } else { nerve };
    // Left V1 route (upper)
    cv.line(chiasm.0, chiasm.1, lgn_l.0, lgn_l.1, trace_a, 4.0, 0.86);
    cv.line(lgn_l.0, lgn_l.1, v1_l.0 - 46.0, v1_l.1, trace_a, 4.0, 0.86);
    // Right V1 route (lower)
    cv.line(chiasm.0, chiasm.1, lgn_r.0, lgn_r.1, trace_a, 4.0, 0.86);
    cv.line(lgn_r.0, lgn_r.1, v1_r.0 - 46.0, v1_r.1, trace_a, 4.0, 0.86);
    let _ = trace_b;
    // Nodes
    cv.circle(chiasm.0, chiasm.1, 7.0, c8(38, 51, 67), 1.0);
    cv.circle(chiasm.0, chiasm.1, 4.0, accent, 0.95);
    cv.circle(lgn_l.0, lgn_l.1, 8.0, c8(38, 51, 67), 1.0);
    cv.circle(lgn_l.0, lgn_l.1, 4.5, trace_a, 0.95);
    cv.circle(lgn_r.0, lgn_r.1, 8.0, c8(38, 51, 67), 1.0);
    cv.circle(lgn_r.0, lgn_r.1, 4.5, trace_a, 0.95);
    cv.text("OPTIC NERVE", 158, 160, 1, label_gray, 0.95, 0);
    cv.text("CHIASM", 242, 162, 1, label_gray, 0.95, 0);
    cv.text("LGN", 300, 122, 1, label_gray, 0.95, 0);
    cv.text("OPTIC RADIATION", 332, 58, 1, dim, 0.95, 0);

    // ---- V1 hemispheres (right side of canvas) -----------------------------
    let draw_v1 = |cv: &mut Canvas, cx: f32, cy: f32, label: &str, active_region: bool, variant: &str, wave: f32, inten: f32| {
        cv.circle(cx, cy, 46.0, c8(30, 40, 53), 1.0);
        // cortical ribbon / gyri
        for k in 0..5 {
            let rr = 38.0 - k as f32 * 7.0;
            cv.circle(cx, cy, rr, if k % 2 == 0 { c8(122, 82, 70) } else { c8(154, 106, 88) }, 0.40);
        }
        cv.circle(cx, cy, 45.0, c8(8, 12, 19), 0.95);
        cv.circle(cx, cy, 43.5, c8(226, 213, 198), 0.86);
        cv.circle(cx, cy, 41.5, c8(177, 112, 102), 0.96);
        cv.circle(cx, cy, 31.0, c8(144, 87, 85), 0.60);
        if active_region {
            if variant == "tia" {
                // persistent ischaemic territory (dark, no positive shimmer)
                for y in -40..=40 {
                    for x in -40..=40 {
                        if (x * x + y * y) < 38 * 38 && x > -5 {
                            cv.blend_l((cx as i32) + x, (cy as i32) + y, c8(24, 15, 21), 0.74 * inten);
                        }
                    }
                }
                cv.text("ISCHAEMIC", (cx - 25.0) as i32, (cy - 4.0) as i32, 1, c8(255, 176, 156), 0.95, 0);
            } else if variant == "csd" {
                let wr = wave.clamp(8.0, 40.0);
                // suppressed zone behind the wave
                for y in -41..=41 {
                    for x in -41..=41 {
                        let d = ((x * x + y * y) as f32).sqrt();
                        if d < wr && d < 39.0 {
                            cv.blend_l((cx as i32) + x, (cy as i32) + y, c8(24, 16, 30), 0.56 * inten);
                        }
                    }
                }
                // zig-zag scintillating border
                let mut prev: Option<(f32, f32)> = None;
                for k in 0..=72 {
                    let a = k as f32 / 72.0 * std::f32::consts::TAU;
                    let zig = if k % 2 == 0 { 3.6 } else { -3.6 };
                    let rr = (wr + zig).min(39.0);
                    let px = cx + rr * a.cos();
                    let py = cy + rr * a.sin();
                    if let Some((qx, qy)) = prev {
                        cv.line(qx, qy, px, py, gold, 2.2, 0.95 * inten);
                    }
                    prev = Some((px, py));
                }
                cv.glow(cx, cy, wr + 8.0, gold, 2.6, 0.20 * inten);
            }
        }
        cv.text(label, (cx + 52.0) as i32, (cy - 4.0) as i32, 1, label_gray, 0.95, 0);
    };
    let v1_active_top = matches!(info.id, "occipital-tia"); // left V1 stroke -> right hemifield loss (schematic)
    let v1_active_bot = matches!(info.id, "cortical-csd");
    let variant = if info.id == "occipital-tia" { "tia" } else { "csd" };
    draw_v1(&mut cv, v1_l.0, v1_l.1, "LEFT V1", v1_active_top, variant, wave_r, env);
    draw_v1(&mut cv, v1_r.0, v1_r.1, "RIGHT V1", v1_active_bot, variant, wave_r, env);
    let (tag, tag_col) = match info.id {
        "cortical-csd" if env > 0.05 => ("SPREADING DEPRESSION", gold),
        "occipital-tia" => ("PERSISTENT HOMONYMOUS LOSS", c8(255, 166, 146)),
        "vasospasm" if env > 0.05 => ("MONOCULAR POSITIVE SHIMMER", gold),
        "vitreoretinal" if env > 0.05 => ("BRIEF MONOCULAR ARC FLASH", gold),
        _ => ("", dim),
    };
    if !tag.is_empty() {
        cv.text(tag, 18, 252, 1, tag_col, 0.92, 0);
    }
    // Phase indicator at the top right, clear of the V1 labels
    cv.text(&format!("PHASE {:02}", (8.0 + t * 28.0) as i32), w - 18, 16, 1, dim, 0.95, 2);

    cv.write_to(pixels);
}

/// First-person visual-field perception for each flash mechanism: OD and OS panels side by side.
pub fn render_flash_view(pixels: &Pixels, mech: usize, t: f32) {
    let w = FLASH_VIEW_W as i32;
    let h = FLASH_VIEW_H as i32;
    let mut cv = Canvas::new_scaled(FLASH_VIEW_W, FLASH_VIEW_H, [11, 16, 23], 2);
    cv.vgrad(0, 0, w, h, c8(15, 22, 31), c8(9, 14, 21));
    let info = oculum_core::flash_mechanism(mech);
    let t = t.clamp(0.0, 1.0);
    let gold = c8(255, 205, 114);
    let ink = c8(7, 10, 16);
    let parchment = c8(231, 220, 198);
    cv.text("WHAT THE PATIENT SEES", 14, 12, 1, c8(220, 230, 240), 0.95, 0);
    let label_dim = c8(132, 148, 165);

    let pw = 162.0_f32;
    let ph = 150.0_f32;
    let top = 40.0_f32;
    let xs = [14.0_f32, 204.0_f32];
    let labels = ["OD · RIGHT EYE", "OS · LEFT EYE"];
    let env = match info.id {
        "vasospasm" => {
            if t < 0.18 {
                ease(t / 0.18)
            } else if t < 0.62 {
                1.0
            } else {
                1.0 - ease((t - 0.62) / 0.38)
            }
        }
        "cortical-csd" => {
            ease((t / 0.10).clamp(0.0, 1.0)) * (1.0 - ease(((t - 0.82) / 0.18).clamp(0.0, 1.0)))
        }
        "vitreoretinal" => (1.0 - (t / 0.38).clamp(0.0, 1.0)).powf(2.0),
        _ => 1.0,
    };
    for (idx, x0) in xs.iter().enumerate() {
        let x = *x0;
        cv.text(labels[idx], x as i32, 28, 1, label_dim, 0.95, 0);
        cv.fill_rect(x as i32, top as i32, pw as i32, ph as i32, c8(35, 46, 60), 1.0);
        // visible field fabric
        let shade = if info.id == "occipital-tia" || info.id == "cortical-csd" { 1.0 } else { 1.0 };
        cv.fill_rect(x as i32 + 3, top as i32 + 3, pw as i32 - 6, ph as i32 - 6, parchment, shade);
        // grid
        let cx = x + pw * 0.5;
        let cy = top + ph * 0.5;
        for g in 1..6 {
            let gx = x + 3.0 + (pw - 6.0) * g as f32 / 6.0;
            cv.line(gx, top + 3.0, gx, top + ph - 3.0, c8(193, 181, 158), 1.0, 0.55);
            let gy = top + 3.0 + (ph - 6.0) * g as f32 / 6.0;
            cv.line(x + 3.0, gy, x + pw - 3.0, gy, c8(193, 181, 158), 1.0, 0.55);
        }
        cv.line(cx, top + 3.0, cx, top + ph - 3.0, c8(96, 88, 76), 1.5, 0.8);
        cv.line(x + 3.0, cy, x + pw - 3.0, cy, c8(96, 88, 76), 1.5, 0.8);
        // foveal fixation cross
        cv.line(cx - 4.0, cy, cx + 4.0, cy, c8(160, 60, 50), 1.6, 0.9);
        cv.line(cx, cy - 4.0, cx, cy + 4.0, c8(160, 60, 50), 1.6, 0.9);
        // physiological blind spot (temporal ~15 deg)
        let bsx = if idx == 0 { x + pw - 24.0 } else { x + 24.0 };
        cv.circle(bsx, cy, 5.5, ink, 0.78);

        match info.id {
            "vasospasm" | "vitreoretinal" => {
                // monocular OD only
                if idx == 0 && env > 0.02 {
                    if info.id == "vasospasm" {
                        // shimmering patch in a mid-peripheral sector, with negative centre
                        let sx = x + pw * 0.66;
                        let sy = top + ph * 0.36;
                        cv.glow(sx, sy, 36.0 + 4.0 * env.sin(), gold, 1.8, 0.55 * env);
                        cv.circle(sx, sy, 15.0, ink, 0.48 * env);
                        // scintillating border
                        for k in 0..18 {
                            let a = k as f32 / 18.0 * std::f32::consts::TAU;
                            let rr = 18.0 + 5.0 * ((k as f32 * 1.9 + t * 12.0).sin());
                            cv.glow(sx + rr * a.cos(), sy + rr * a.sin(), 5.5, c8(255, 242, 205), 2.2, 0.95 * env);
                        }
                        cv.text("SHIMMER", (x + 8.0) as i32, (top + ph - 14.0) as i32, 1, c8(140, 96, 32), 0.9 * env, 0);
                    } else {
                        // brief peripheral arc flash
                        let fx = x + pw * 0.84;
                        let fy = top + ph * 0.34;
                        for k in 0..7 {
                            let a0 = -0.6 + k as f32 * 0.2;
                            let r0 = 10.0 + (k as f32 % 2.0) * 5.0;
                            cv.line(fx - r0 * a0.cos(), fy - r0 * a0.sin(), fx - r0 * (a0 + 0.12).cos(), fy - r0 * (a0 + 0.12).sin(), c8(255, 240, 195), 2.2, env);
                        }
                        cv.glow(fx - 12.0, fy, 28.0, gold, 2.0, 0.75 * env);
                        cv.text("BRIEF ARC", (x + 8.0) as i32, (top + ph - 14.0) as i32, 1, c8(140, 96, 32), 0.9 * env, 0);
                    }
                }
            }
            "cortical-csd" | "occipital-tia" => {
                // homonymous right-hemifield loss: right half of each panel (x > cx)
                let right_x0 = cx + 1.0;
                let right_w = (x + pw - 3.0 - right_x0).max(1.0);
                if info.id == "occipital-tia" {
                    cv.fill_rect(right_x0 as i32, (top + 3.0) as i32, right_w as i32, (ph - 6.0) as i32, ink, 0.84);
                    cv.text("FIELD LOST", (right_x0 + 4.0) as i32, (cy + 22.0) as i32, 1, c8(255, 170, 150), 0.9, 0);
                } else if env > 0.02 {
                    let frac = (0.18 + 0.80 * ease(t)).min(1.0);
                    let cut = cx + right_w * frac;
                    cv.fill_rect(right_x0 as i32, (top + 3.0) as i32, (cut - right_x0).max(0.0) as i32, (ph - 6.0) as i32, ink, 0.72 * env);
                    // scintillating zig-zag border near the advancing edge
                    let mut yy = top + 5.0;
                    let mut flip = 1.0;
                    while yy < top + ph - 6.0 {
                        let x1 = cut + 4.0 * flip;
                        let y1 = (yy + 6.0).min(top + ph - 4.0);
                        cv.line(cut, yy, x1, y1.min(top + ph - 4.0), gold, 2.2, 0.95 * env);
                        cv.glow(x1, y1, 6.0, gold, 2.0, 0.65 * env);
                        yy += 6.0;
                        flip = -flip;
                    }
                }
            }
            _ => {}
        }
        // frame outline
        cv.fill_rect(x as i32, top as i32, pw as i32, 1, c8(74, 90, 108), 0.9);
        cv.fill_rect(x as i32, (top + ph - 1.0) as i32, pw as i32, 1, c8(74, 90, 108), 0.9);
        cv.fill_rect(x as i32, top as i32, 1, ph as i32, c8(74, 90, 108), 0.9);
        cv.fill_rect((x + pw - 1.0) as i32, top as i32, 1, ph as i32, c8(74, 90, 108), 0.9);
    }
    let footer = match info.id {
        "vasospasm" => format!("MONOCULAR · POSITIVE SHIMMER · {}", if env < 0.08 { "RESOLVED" } else { "ACTIVE" }),
        "cortical-csd" => format!("HOMONYMOUS · RIGHT FIELD · WAVE {}", if env < 0.05 { "RESOLVED" } else { "MARCHING" }),
        "vitreoretinal" => format!("MONOCULAR · PERIPHERAL ARC · {}", if env < 0.08 { "GONE" } else { "BRIEF" }),
        _ => "HOMONYMOUS · PERSISTENT · NO SHIMMER".to_string(),
    };
    cv.text(&footer, 14, h - 16, 1, c8(170, 184, 200), 0.95, 0);
    // phase progress strip along bottom
    cv.fill_rect(14, h - 6, (w - 28) as i32, 2, c8(35, 47, 61), 1.0);
    cv.fill_rect(14, h - 6, ((w - 28) as f32 * t) as i32, 2, c8(6, 150, 215), 1.0);
    cv.write_to(pixels);
}
