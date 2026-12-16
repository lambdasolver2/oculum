//! Charcoal atlas surfaces with warm landmarks and ivory type. Colours are linear.

use rune::{Align, Color, Drag, El, Phase, ScrollSpec, TextStyle, Tx, col, el, row, text};

mod scroll;

/* ------------------------------- palette --------------------------------- */

const fn rgb(r: f32, g: f32, b: f32) -> Color { Color { r, g, b, a: 1.0 } }
pub const BG: Color = rgb(0.004025, 0.005182, 0.006049); // #0d1012
pub const PANEL: Color = rgb(0.011, 0.013, 0.016);
pub const PANEL_HEAD: Color = rgb(0.016, 0.019, 0.023);
pub const CARD: Color = rgb(0.022, 0.026, 0.032);
pub const CARD_HI: Color = rgb(0.055, 0.061, 0.070);
pub const INSET: Color = rgb(0.008, 0.010, 0.013);
pub const BORDER: Color = rgb(0.046, 0.052, 0.061);
pub const BORDER_HI: Color = rgb(0.115, 0.128, 0.14);
pub const TEXT: Color = rgb(0.96, 0.94, 0.88);
pub const PANEL_TEXT: Color = rgb(0.74, 0.76, 0.79);
pub const MUTED: Color = rgb(0.57, 0.60, 0.65);
pub const DIM: Color = rgb(0.44, 0.47, 0.51);
pub const ACCENT: Color = rgb(0.95, 0.65, 0.18);
pub const ACCENT_DIM: Color = rgb(0.084, 0.063, 0.029);
pub const ACCENT_INK: Color = rgb(1.0, 0.77, 0.35);
pub const GOLD: Color = ACCENT;
pub const GOLD_BG: Color = ACCENT_DIM;
pub const WARN: Color = rgb(1.0, 0.49, 0.18);
pub const RED: Color = rgb(1.0, 0.26, 0.23);
pub const PURPLE: Color = rgb(0.59, 0.41, 0.98);
pub const BLUE: Color = rgb(0.25, 0.57, 0.98);
pub const AMBER: Color = GOLD;
pub const GREEN: Color = rgb(0.20, 0.78, 0.52);

// Technical viewport colours (the 3D and raster surfaces stay dark for contrast).
pub const STAGE: Color = BG;
pub const STAGE_PANEL: Color = Color { r: 0.014443, g: 0.017641, b: 0.027320, a: 0.92 }; // dark overlay base
pub const ON_DARK: Color = Color { r: 0.80, g: 0.86, b: 0.91, a: 1.0 };
pub const ON_DARK_MUTED: Color = Color { r: 0.44, g: 0.52, b: 0.60, a: 1.0 };

/// Kept as a function so callers can express tints without importing Color directly.
pub fn alpha(c: Color, a: f32) -> Color {
    c.alpha(a)
}

pub fn hexc(s: &str, fallback: Color) -> Color {
    // The clinical catalogue includes inks intended for paper. Lift their
    // luminance on charcoal while retaining the hue of each domain.
    let c = rune::hex(s).unwrap_or(fallback);
    let l = 0.2126*c.r + 0.7152*c.g + 0.0722*c.b;
    if l >= 0.52 {return c;}
    let f = (0.52-l)/(1.0-l);
    rgb(c.r+(1.0-c.r)*f,c.g+(1.0-c.g)*f,c.b+(1.0-c.b)*f)
}

pub fn glass() -> Color {
    PANEL.alpha(0.99)
}

pub fn glass_border() -> Color {
    BORDER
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
        .h(36.0)
        .px(13.0)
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

/// Wrap an existing vertical scroll column in a stable, keyed area with an overlay thumb.
pub fn scrollable(key: String, content: El) -> El {
    scroll::wrap(key, content)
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

/// Compact control using the same ivory selection as the body toolbar.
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
        .h(28.0)
        .px(8.0)
        .center()
        .radius(14.0)
        .fill(if active { TEXT } else { CARD })
        .border(1.0, if active { TEXT } else { BORDER })
        .hover_fill(if active { TEXT } else { CARD_HI })
        .press_fill(if active { GOLD }else{INSET})
        .child(txt(
            label,
            10.4,
            600.0,
            if active { BG } else { PANEL_TEXT },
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
        .radius(12.0)
        .fill(if active { ACCENT } else { CARD })
        .border(1.0, if active { ACCENT } else { BORDER })
        .hover_fill(if active { ACCENT } else { CARD_HI })
        .child(txt(
            label,
            9.4,
            600.0,
            if active { BG } else { PANEL_TEXT },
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
        .size(28.0, 28.0)
        .center()
        .radius(14.0)
        .fill(if active { ACCENT_DIM } else { CARD })
        .border(1.0, if active { ACCENT.alpha(0.55) } else { BORDER })
        .hover_fill(CARD_HI)
        .press_fill(INSET)
        .child(txt(glyph, 11.0, 650.0, if active { ACCENT_INK } else { PANEL_TEXT }))
        .on_press(move |s: &mut crate::state::AppState| on_press(s))
}

/// Drag slider with a compact label/value header.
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
    stepped_slider(key,label,value,min,max,display,width,(max-min)/100.,get,set)
}

#[allow(clippy::too_many_arguments)]
pub fn stepped_slider(
    key: &'static str, label: &'static str, value:f32, min:f32, max:f32, display:String,
    width:f32, step:f32,
    get: fn(&crate::state::AppState) -> f32,
    set: fn(&mut crate::state::AppState, f32),
) -> El {
    const KNOB: f32 = 16.0;
    const BAR: f32 = 5.0;
    const H: f32 = 24.0;
    let width = width.max(48.0);
    let travel = (width - KNOB).max(1.0);
    let u = ((value - min) / (max - min).max(1e-6)).clamp(0.0, 1.0);
    let to_value = move |x: f32| min + ((x - KNOB / 2.0) / travel).clamp(0.0, 1.0) * (max - min);
    let step_f64 = f64::from(step);
    let track = el()
        .key("slider")
        .role("slider")
        .label(label)
        .range_value(f64::from(value), f64::from(min), f64::from(max))
        .range_step(step_f64)
        .a11y_value(display.clone())
        .focusable(true)
        .size(width, H)
        .on_step(move |s: &mut crate::state::AppState, steps: i32, tx| {
            let cur = get(s);
            set(s, (cur + steps as f32 * step).clamp(min, max));
            if !s.body.active {s.mark_slider();}
            tx.instant();
        })
        .on_set_value(move |s: &mut crate::state::AppState, v: f64, _| {
            set(s, (v as f32).clamp(min, max));
        })
        .on_drag(move |s: &mut crate::state::AppState, d: &mut Drag, tx: &mut Tx| match d.phase {
            Phase::Down => {
                d.data = get(s);
                if !d.press_mods().shift { set(s, to_value(d.x)); }
                tx.instant();
                // Live slider: 3D renders a lite (fewer steps, no supersampling) frame while the
                // knob moves; full quality returns ~150 ms after it stops.
                if !s.body.active {s.mark_slider();}
                tx.wake_after(std::time::Duration::from_millis(60));
            }
            Phase::Move => {
                let v=if d.press_mods().shift { d.data + d.dx*step } else { to_value(d.x) };
                set(s, v.clamp(min,max));
                if !s.body.active {s.mark_slider();}
                tx.instant();
                tx.wake_after(std::time::Duration::from_millis(60));
            }
            Phase::Up => {
                if d.cancelled() {
                    set(s, d.data);
                }
                if !s.body.active {s.mark_slider();}
                tx.instant();
                tx.wake_after(std::time::Duration::from_millis(60));
            }
        })
        .child(
            el()
                .key("track")
                .size(width, BAR)
                .absolute(0.0, (H - BAR) / 2.0)
                .radius(BAR*0.5)
                .fill(BORDER_HI),
        )
        .child(
            el()
                .key("fill")
                .size(KNOB / 2.0 + u * travel, BAR)
                .absolute(0.0, (H - BAR) / 2.0)
                .radius(BAR*0.5)
                .fill(Color::srgb(0xd0bb92)),
        )
        .child(
            el()
                .key("knob")
                .size(KNOB, KNOB)
                .absolute(u * travel, (H - KNOB) / 2.0)
                .radius(KNOB*0.5)
                .fill(Color::srgb(0xecd4a1))
                .border(1.25, BG)
                .shadow(0.0, 2.0, BG.alpha(0.50)),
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
                .child(txt(label, 10.2, 550.0, PANEL_TEXT).min_w(0.).grow(1.).wrap())
                .child(txt(display, 10.2, 650.0, ACCENT_INK).align(Align::End)),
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

pub const TOPBAR_H: f32 = 52.0;
pub const CONTROL_GAP:f32=6.;
/// Let text determine the width; preserve the same inset in either state.
pub fn segment_button(label:impl Into<String>,active:bool,size:f32,action:impl Fn(&mut crate::state::AppState) + 'static)->El{
    let label=label.into();
    el().role("button").label(label.clone()).focusable(true)
        .h(30.).px(10.).center().radius(16.)
        .fill(if active {ACCENT}else{CARD})
        .hover_fill(if active {ACCENT_INK}else{CARD_HI})
        .press_fill(if active {ACCENT}else{ACCENT_DIM})
        .child(txt(label,size,650.,if active{BG}else{TEXT}).single_line())
        .on_press(move|s:&mut crate::state::AppState,tx:&mut Tx|{action(s);tx.instant();})
}
pub fn segmented()->El {
    row().gap(CONTROL_GAP).center_y().padding(4.).radius(22.).fill(glass()).border(1.,BORDER)
}
pub fn system_width(w:f32)->f32{
    if w<860. {w-16.}else if w<980. {231.}else{268.}
}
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
    pub fn atlas(w:f32,h:f32,left:bool,right:bool)->Self{
        let mut m=Self::compute(w,h,left,right);
        m.left_w=system_width(m.w);
        if m.w>=860. && left {
            let start=20.+m.left_w+10.;
            m.center_w-=start-m.center_x;
            m.center_x=start;
        }
        m
    }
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
        if w<860.{
            return Self{w,h,main_h,left_w:w-16.,right_w:w-16.,center_x:6.,center_w:w-12.,left_open:true,right_open:true};
        }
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
        .radius(16.0)
        .fill(glass())
        .border(1.0, glass_border())
        .shadow(5.0, 22.0, BG.alpha(0.4))
        .clip_rounded(16.0);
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
    let title = title.into();
    let body = scrollable(format!("panel-{title}"), body.grow(1.0).min_h(0.0));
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
