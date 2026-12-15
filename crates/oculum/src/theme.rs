//! Flat light-studio design system for OCULUM, modelled on professional CAD / simulation
//! workspaces: white translucent flat panels, thin cool-grey rules, a single engineering blue
//! accent, square corners, compact type and tabular readouts.
//!
//! The 3D/pixel viewports stay dark so the anatomy and rendered scenes keep their contrast while
//! the surrounding chrome reads like a technical instrument rather than a neon dashboard.

use rune::{Align, Color, Drag, El, Phase, ScrollSpec, TextStyle, Tx, col, el, row, text};

/* ------------------------------- palette --------------------------------- */

fn lin(hex: u32) -> Color {
    Color::srgb(hex)
}

// Light workspace + flat panels.
pub const BG: Color = Color { r: 0.806952, g: 0.846873, b: 0.887923, a: 1.0 }; // #e8edf2
pub const PANEL: Color = Color { r: 0.938686, g: 0.955973, b: 0.973445, a: 1.0 }; // #f8fafc
pub const PANEL_HEAD: Color = Color { r: 0.854993, g: 0.871367, b: 0.887923, a: 1.0 }; // #eef0f2
pub const CARD: Color = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }; // #ffffff
pub const CARD_HI: Color = Color { r: 0.791298, g: 0.896269, b: 0.964686, a: 1.0 }; // #e6f3fb
pub const INSET: Color = Color { r: 0.887923, g: 0.913099, b: 0.938686, a: 1.0 }; // #f2f5f8
pub const BORDER: Color = Color { r: 0.672443, g: 0.708376, b: 0.745404, a: 1.0 }; // #d6dbe0
pub const BORDER_HI: Color = Color { r: 0.473531, g: 0.55834, b: 0.64448, a: 1.0 }; // #b7c5d2
pub const TEXT: Color = Color { r: 0.012983, g: 0.023153, b: 0.03434, a: 1.0 }; // #1e2a34
pub const PANEL_TEXT: Color = Color { r: 0.043735, g: 0.064803, b: 0.088656, a: 1.0 }; // #3b4854
pub const MUTED: Color = Color { r: 0.14996, g: 0.187821, b: 0.234551, a: 1.0 }; // #6c7885
pub const DIM: Color = Color { r: 0.313989, g: 0.371238, b: 0.434154, a: 1.0 }; // #98a4b0
pub const ACCENT: Color = Color { r: 0.001821, g: 0.304987, b: 0.679542, a: 1.0 }; // #0696d7
pub const ACCENT_DIM: Color = Color { r: 0.760525, g: 0.887923, b: 0.964686, a: 1.0 }; // #e2f2fb
pub const ACCENT_INK: Color = Color { r: 0.002125, g: 0.109462, b: 0.238398, a: 1.0 }; // #075d86
pub const GOLD: Color = Color { r: 0.376262, g: 0.127438, b: 0.005182, a: 1.0 }; // #a56410
pub const GOLD_BG: Color = Color { r: 1.0, g: 0.913099, b: 0.760525, a: 1.0 }; // #fff5e2
pub const WARN: Color = Color { r: 0.456411, g: 0.0865, b: 0.002732, a: 1.0 }; // #b45309
pub const RED: Color = Color { r: 0.456411, g: 0.016807, b: 0.009134, a: 1.0 }; // #b42318
pub const PURPLE: Color = Color { r: 0.152926, g: 0.057805, b: 0.462077, a: 1.0 }; // #6d44b5
pub const BLUE: Color = Color { r: 0.0185, g: 0.174647, b: 0.450786, a: 1.0 }; // #2574b3
pub const AMBER: Color = Color { r: 0.376262, g: 0.127438, b: 0.005182, a: 1.0 }; // #a56410
pub const GREEN: Color = Color { r: 0.007499, g: 0.194618, b: 0.045186, a: 1.0 }; // #157a3c

// Technical viewport colours (the 3D and raster surfaces stay dark for contrast).
pub const STAGE: Color = Color { r: 0.004391, g: 0.006049, b: 0.010960, a: 1.0 }; // #0d1119
pub const STAGE_PANEL: Color = Color { r: 0.014443, g: 0.017641, b: 0.027320, a: 0.92 }; // dark overlay base
pub const ON_DARK: Color = Color { r: 0.80, g: 0.86, b: 0.91, a: 1.0 };
pub const ON_DARK_MUTED: Color = Color { r: 0.44, g: 0.52, b: 0.60, a: 1.0 };

/// Kept as a function so callers can express tints without importing Color directly.
pub fn alpha(c: Color, a: f32) -> Color {
    c.alpha(a)
}

pub fn hexc(s: &str, fallback: Color) -> Color {
    rune::hex(s).unwrap_or(fallback)
}

/// A hairline-tinted translucent white for floating panels over the dark 3D stage.
pub fn glass() -> Color {
    Color::srgb(0xf8fafc).alpha(0.965)
}

pub fn glass_border() -> Color {
    Color::srgb(0xc9d3dc).alpha(0.95)
}

/* ------------------------------- typography ------------------------------- */

/// Global readability scale for all UI text (sizes in the code are design sizes; small sizes
/// get a little more boost than large ones so dense panels stay legible).
pub fn ts(size: f32) -> f32 {
    if size < 12.0 { size * 1.16 } else { size * 1.08 }
}

pub fn style(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(ts(size), weight)
}

pub fn body_style(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(ts(size), weight).lh(ts(size) * 1.42)
}

pub fn caption_style(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(ts(size), weight).tracking(0.45)
}

/// Single-line text with explicit size / weight / colour.
pub fn txt(content: impl Into<String>, size: f32, weight: f32, color: Color) -> El {
    text(content.into()).font(style(size, weight)).color(color)
}

/// Uppercase instrument label: small, tracked, blue.
pub fn eyebrow(content: impl Into<String>) -> El {
    text(content.into())
        .font(caption_style(9.0, 700.0))
        .color(ACCENT)
}

pub fn section_title(content: impl Into<String>) -> El {
    txt(content, 14.5, 650.0, TEXT)
}

/// Wrapping body copy. Line height is explicit so dense panels stay readable.
pub fn para(content: impl Into<String>, size: f32, color: Color) -> El {
    text(content.into())
        .font(body_style(size, 400.0))
        .color(color)
        .w_full()
        .wrap()
}

pub fn lead(content: impl Into<String>) -> El {
    para(content, 11.5, PANEL_TEXT)
}

pub fn note(content: impl Into<String>, color: Color) -> El {
    text(content.into())
        .font(body_style(10.0, 450.0))
        .color(color)
        .w_full()
        .wrap()
}

/// Paragraph that lives inside a horizontal row: wraps at the remaining width.
pub fn flex_para(content: impl Into<String>, size: f32, color: Color) -> El {
    text(content.into())
        .font(body_style(size, 400.0))
        .color(color)
        .grow(1.0)
        .min_w(0.0)
        .wrap()
}

pub fn flex_note(content: impl Into<String>, color: Color) -> El {
    flex_para(content, 10.0, color)
}

/* ------------------------------- structures ------------------------------- */

pub fn rule_line() -> El {
    el().w_full().h(1.0).fill(BORDER)
}

/// 22 pt flat panel header strip, like a docked CAD browser / results pane.
pub fn panel_strip(title: impl Into<String>, right: Option<El>) -> El {
    let mut strip = row()
        .w_full()
        .h(24.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .fill(PANEL_HEAD)
        .border_sides([0.0, 0.0, 1.0, 0.0], BORDER);
    strip = strip.child(
        text(title.into())
            .font(caption_style(9.2, 650.0))
            .color(PANEL_TEXT)
            .grow(1.0),
    );
    if let Some(r) = right {
        strip = strip.child(r);
    }
    strip
}

pub fn panel_head(kicker: &'static str, title: impl Into<String>) -> El {
    col()
        .w_full()
        .gap(2.0)
        .child(eyebrow(kicker))
        .child(
            text(title.into())
                .font(style(14.2, 650.0))
                .color(TEXT)
                .w_full()
                .wrap(),
        )
}

pub fn block_title(content: impl Into<String>) -> El {
    text(content.into())
        .font(caption_style(8.8, 700.0))
        .color(MUTED)
}

pub fn badge(label: impl Into<String>, color: Color) -> El {
    el()
        .h(16.0)
        .px(5.0)
        .center()
        .radius(2.0)
        .fill(color.alpha(0.10))
        .child(txt(label, 8.4, 650.0, color))
}

pub fn chip(label: impl Into<String>, color: Color) -> El {
    el()
        .h(19.0)
        .px(6.0)
        .center()
        .radius(2.0)
        .fill(CARD)
        .border(1.0, BORDER)
        .child(txt(label, 9.2, 500.0, color))
}

pub fn bullet(content: impl Into<String>, color: Color) -> El {
    row()
        .w_full()
        .gap(6.0)
        .items_start()
        .child(el().size(4.0, 4.0).mt(5.0).radius(1.0).fill(color))
        .child(
            text(content.into())
                .font(body_style(10.8, 400.0))
                .color(PANEL_TEXT)
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
}

pub fn hscroll_off(el_: El) -> El {
    el_.scroll(ScrollSpec { stick_bottom: false })
}

/* --------------------------------- cards ---------------------------------- */

/// White document card with a thin rule and only a whisper of elevation.
pub fn card(content: El) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .padding(10.0)
        .gap(7.0)
        .radius(3.0)
        .fill(CARD)
        .border(1.0, BORDER)
        .shadow(1.0, 3.0, Color::srgb(0x1e2a34).alpha(0.06))
        .child(content)
}

/// Flat inset card for dense secondary content inside a card.
pub fn card2(content: El) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .padding(9.0)
        .gap(5.0)
        .radius(2.0)
        .fill(INSET)
        .border(1.0, BORDER)
        .child(content)
}

/// Section heading bar used inside long documents (Case, Vision detail).
pub fn section_header(num: &'static str, title: &'static str) -> El {
    row()
        .w_full()
        .gap(8.0)
        .center_y()
        .padding(0.0)
        .pb(4.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], BORDER)
        .child(txt(num, 10.0, 700.0, ACCENT))
        .child(txt(title, 13.0, 650.0, TEXT).grow(1.0))
}

/* -------------------------------- controls -------------------------------- */

/// Compact toolbar button. `active` gives the blue selected state.
pub fn button(
    label: impl Into<String>,
    active: bool,
    on_press: impl Fn(&mut crate::state::AppState) + 'static,
) -> El {
    button_keyed(None, label, active, on_press)
}

pub fn button_keyed(
    key: Option<String>,
    label: impl Into<String>,
    active: bool,
    on_press: impl Fn(&mut crate::state::AppState) + 'static,
) -> El {
    let mut b = el()
        .role("button")
        .focusable(true)
        .h(24.0)
        .px(8.0)
        .center()
        .radius(3.0)
        .fill(if active { ACCENT_DIM } else { CARD })
        .border(1.0, if active { ACCENT.alpha(0.55) } else { BORDER })
        .hover_fill(if active { ACCENT_DIM } else { CARD_HI })
        .press_fill(INSET)
        .child(txt(
            label,
            9.8,
            600.0,
            if active { ACCENT_INK } else { PANEL_TEXT },
        ))
        .on_press(move |s: &mut crate::state::AppState| on_press(s));
    if let Some(k) = key {
        b = b.key(k);
    }
    b
}

/// Rectangular segmented toggle. Active = solid engineering blue with white label.
pub fn pill(
    label: impl Into<String>,
    active: bool,
    on_press: impl Fn(&mut crate::state::AppState) + 'static,
) -> El {
    el()
        .role("button")
        .focusable(true)
        .h(23.0)
        .px(8.0)
        .center()
        .radius(3.0)
        .fill(if active { ACCENT } else { CARD })
        .border(1.0, if active { ACCENT } else { BORDER })
        .hover_fill(if active { ACCENT } else { CARD_HI })
        .child(txt(
            label,
            9.4,
            600.0,
            if active { Color::WHITE } else { PANEL_TEXT },
        ))
        .on_press(move |s: &mut crate::state::AppState| on_press(s))
}

/// Small square icon button with a character glyph.
pub fn icon_button(
    glyph: &'static str,
    active: bool,
    on_press: impl Fn(&mut crate::state::AppState) + 'static,
) -> El {
    el()
        .role("button")
        .focusable(true)
        .size(23.0, 23.0)
        .center()
        .radius(3.0)
        .fill(if active { ACCENT_DIM } else { CARD })
        .border(1.0, if active { ACCENT.alpha(0.55) } else { BORDER })
        .hover_fill(CARD_HI)
        .press_fill(INSET)
        .child(txt(glyph, 11.0, 650.0, if active { ACCENT_INK } else { PANEL_TEXT }))
        .on_press(move |s: &mut crate::state::AppState| on_press(s))
}

/// Drag slider with a compact label/value header and a blue-filled track.
#[allow(clippy::too_many_arguments)]
pub fn slider(
    key: &'static str,
    label: &'static str,
    value: f32,
    min: f32,
    max: f32,
    display: String,
    width: f32,
    get: fn(&crate::state::AppState) -> f32,
    set: fn(&mut crate::state::AppState, f32),
) -> El {
    const KNOB: f32 = 11.0;
    const BAR: f32 = 3.0;
    const H: f32 = 18.0;
    let width = width.max(48.0);
    let travel = (width - KNOB).max(1.0);
    let u = ((value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0);
    let to_value = move |x: f32| (min + ((x - KNOB / 2.0) / travel).clamp(0.0, 1.0) * (max - min));
    let step = (max - min) / 100.0;
    let step_f64 = f64::from(step.max(1e-4));
    let track = el()
        .key("slider")
        .role("slider")
        .label(label)
        .range_value(f64::from(value), f64::from(min), f64::from(max))
        .range_step(step_f64)
        .a11y_value(display.clone())
        .focusable(true)
        .size(width, H)
        .on_step(move |s: &mut crate::state::AppState, steps: i32, _| {
            let cur = get(s);
            set(s, (cur + steps as f32 * step).clamp(min, max));
        })
        .on_set_value(move |s: &mut crate::state::AppState, v: f64, _| {
            set(s, (v as f32).clamp(min, max));
        })
        .on_drag(move |s: &mut crate::state::AppState, d: &mut Drag, tx: &mut Tx| match d.phase {
            Phase::Down => {
                d.data = get(s);
                set(s, to_value(d.x));
                // Live slider: 3D renders a lite (fewer steps, no supersampling) frame while the
                // knob moves; full quality returns ~150 ms after it stops.
                s.mark_slider();
                tx.wake_after(std::time::Duration::from_millis(60));
            }
            Phase::Move => {
                set(s, to_value(d.x));
                s.mark_slider();
                tx.instant();
                tx.wake_after(std::time::Duration::from_millis(60));
            }
            Phase::Up => {
                if d.cancelled() {
                    set(s, d.data);
                }
                s.mark_slider();
                tx.wake_after(std::time::Duration::from_millis(60));
            }
        })
        .child(
            el()
                .key("track")
                .size(width, BAR)
                .absolute(0.0, (H - BAR) / 2.0)
                .radius(1.5)
                .fill(lin(0xd3dce4)),
        )
        .child(
            el()
                .key("fill")
                .size(KNOB / 2.0 + u * travel, BAR)
                .absolute(0.0, (H - BAR) / 2.0)
                .radius(1.5)
                .fill(ACCENT),
        )
        .child(
            el()
                .key("knob")
                .size(KNOB, KNOB)
                .absolute(u * travel, (H - KNOB) / 2.0)
                .radius(5.5)
                .fill(Color::WHITE)
                .border(1.5, ACCENT)
                .shadow(0.0, 2.0, Color::srgb(0x1e2a34).alpha(0.22)),
        );
    col()
        .key(key)
        .w(width)
        .min_w(0.0)
        .gap(2.0)
        .child(
            row()
                .w(width)
                .justify_between()
                .center_y()
                .child(txt(label, 9.4, 500.0, MUTED))
                .child(txt(display, 9.4, 650.0, TEXT).align(Align::End)),
        )
        .child(track)
}

/// Small readout row with a muted label and a tabular-weight value.
pub fn metric_row(label: &str, value: String, color: Color) -> El {
    row()
        .w_full()
        .min_w(0.0)
        .items_start()
        .justify_between()
        .gap(8.0)
        .py(3.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], BORDER.alpha(0.55))
        .child(flex_para(label, 9.8, PANEL_TEXT))
        .child(txt(value, 9.8, 650.0, color))
}

/* ------------------------------ responsive shell --------------------------- */

pub const TOPBAR_H: f32 = 38.0;
pub const FOOTER_H: f32 = 46.0;
pub const RAIL_W: f32 = 28.0;

/// Layout metrics derived from the real root size every frame. Panels are flat overlays on the
/// stage, so their widths adapt instead of pushing a fixed column off the right edge.
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub w: f32,
    pub h: f32,
    pub main_h: f32,
    pub left_w: f32,
    pub right_w: f32,
    /// Unoccluded centre column between the floating side panels.
    pub center_x: f32,
    pub center_w: f32,
    pub left_open: bool,
    pub right_open: bool,
}

impl Metrics {
    pub fn compute(w: f32, h: f32, left_open: bool, right_open: bool) -> Self {
        let w = w.max(320.0);
        let h = h.max(360.0);
        let (left_w, right_w) = if w >= 1200.0 {
            (248.0, 304.0)
        } else if w >= 1000.0 {
            (222.0, 268.0)
        } else {
            (204.0, 248.0)
        };
        let main_h = (h - TOPBAR_H - FOOTER_H).max(120.0);
        let left_edge = if left_open { 8.0 + left_w } else { 8.0 + RAIL_W };
        let right_edge = if right_open { 8.0 + right_w } else { 8.0 + RAIL_W };
        let center_x = left_edge + 10.0;
        let center_w = (w - right_edge - 10.0 - center_x).max(120.0);
        Self {
            w,
            h,
            main_h,
            left_w,
            right_w,
            center_x,
            center_w,
            left_open,
            right_open,
        }
    }

    pub fn panel_h(&self) -> f32 {
        (self.main_h - 16.0).max(100.0)
    }

    pub fn left_x(&self) -> f32 {
        8.0
    }

    pub fn right_x(&self) -> f32 {
        let w = if self.right_open { self.right_w } else { RAIL_W };
        self.w - 8.0 - w
    }

    pub fn left_rail_x(&self) -> f32 {
        8.0
    }

    pub fn right_rail_x(&self) -> f32 {
        self.w - 8.0 - RAIL_W
    }
}

/// Build a flat overlay panel with a docked header strip and a scrollable body.
/// `collapse` toggles the matching side panel; pass `None` when the panel cannot collapse.
pub fn flat_panel(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: impl Into<String>,
    right: Option<El>,
    collapse: Option<bool>,
    body: El,
) -> El {
    let mut panel = col()
        .absolute(x, y)
        .w(w)
        .h(h)
        .min_w(0.0)
        .radius(3.0)
        .fill(glass())
        .border(1.0, glass_border())
        .shadow(2.0, 12.0, Color::srgb(0x0b1119).alpha(0.22))
        .clip_rounded(3.0);
    let mut right = right;
    if let Some(is_left) = collapse {
        let btn = el()
            .role("button")
            .focusable(true)
            .size(17.0, 17.0)
            .center()
            .radius(2.0)
            .fill(CARD)
            .border(1.0, BORDER)
            .hover_fill(CARD_HI)
            .press_fill(INSET)
            .label(if is_left { "Close left panel" } else { "Close right panel" })
            .child(txt("×", 12.5, 600.0, MUTED))
            .on_press(move |s: &mut crate::state::AppState| {
                if is_left {
                    s.toggle_left_panel();
                } else {
                    s.toggle_right_panel();
                }
            });
        right = Some(match right {
            Some(r) => row().gap(4.0).center_y().child(r).child(btn),
            None => btn,
        });
    }
    panel = panel.child(panel_strip(title, right)).child(body);
    panel
}

/// Small reopen tab shown when a floating side panel is collapsed.
pub fn panel_rail(x: f32, y: f32, label: &'static str, is_left: bool) -> El {
    let glyph = if is_left { "»" } else { "«" };
    el()
        .absolute(x, y)
        .role("button")
        .focusable(true)
        .w(RAIL_W)
        .h(26.0)
        .center()
        .radius(3.0)
        .fill(glass())
        .border(1.0, glass_border())
        .shadow(1.0, 6.0, Color::srgb(0x0b1119).alpha(0.20))
        .label(label)
        .child(txt(glyph, 14.0, 650.0, ACCENT_INK))
        .on_press(move |s: &mut crate::state::AppState| {
            if is_left {
                s.toggle_left_panel();
            } else {
                s.toggle_right_panel();
            }
        })
}

/// Compute slider width when N sliders share a row of `avail` points.
pub fn slider_width(avail: f32, cols: usize) -> f32 {
    let gap = 12.0;
    ((avail - gap * (cols.saturating_sub(1) as f32)) / cols as f32).clamp(54.0, 196.0)
}

/// White technical card with a docked 24 pt header strip (used by Vision / Case / Optics
/// workspaces). Keeps the flat CAD look while separating dense content into readable sections.
pub fn section_card(title: impl Into<String>, right: Option<El>, body: El) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .radius(3.0)
        .fill(CARD)
        .border(1.0, BORDER)
        .shadow(1.0, 4.0, Color::srgb(0x1e2a34).alpha(0.07))
        .clip_rounded(3.0)
        .child(panel_strip(title, right))
        .child(col().w_full().min_w(0.0).padding(9.0).gap(7.0).child(body))
}
