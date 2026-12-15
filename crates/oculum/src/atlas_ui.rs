//! Atlas tab: flat anatomy browser, full-bleed 3D stage with floating viewport controls, and a
//! collapsible inspector showing the selected structure and active pathophysiology.

use oculum_core::{STRUCTURES, SYSTEMS, SystemId, structure};
use oculum_vision::SCENARIOS;
use rune::{
    Color, Cx, Drag, El, MagnifyEvent, Phase, ScrollSpec, ShaderSpec, ShaderStatus, TextStyle, Tx,
    WheelEvent, col, el, row, text_input,
};

use crate::eye_shader::{anchor_for, camera_cfg, eye_shader, pick_structure, project_point};
use crate::state::{
    AppState, CameraPreset, Mode, evidence_color, pupil_radius_for_light, visible_structures,
};
use crate::theme::*;

fn focus_preset_for(id: &str) -> CameraPreset {
    match id {
        "retina" | "macula" | "fovea" | "rpe" | "choroid" | "optic-disc" | "retinal-arteries"
        | "retinal-veins" | "central-retinal-vessels" | "posterior-ciliary-arteries"
        | "vortex-veins" | "episcleral-vessels" => CameraPreset::Fundus,
        "optic-nerve" | "visual-pathway" | "v1" | "short-ciliary-nerves" => CameraPreset::Pathway,
        "extraocular-muscles" => CameraPreset::Orbit,
        "cornea" | "tear-film" | "limbus" | "iris" | "pupil" | "lens" | "anterior-chamber"
        | "aqueous" | "ciliary-body" | "zonules" => CameraPreset::Anterior,
        _ => CameraPreset::Home,
    }
}

/// Compact dark-viewport toolbar button (smaller than the light-panel buttons).
fn stage_btn(
    label: impl Into<String>,
    active: bool,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    el()
        .role("button")
        .focusable(true)
        .h(21.0)
        .px(6.0)
        .center()
        .radius(2.0)
        .fill(if active { ACCENT } else { CARD })
        .border(1.0, if active { ACCENT } else { BORDER })
        .hover_fill(if active { ACCENT } else { CARD_HI })
        .press_fill(INSET)
        .child(txt(
            label,
            8.8,
            600.0,
            if active { Color::WHITE } else { PANEL_TEXT },
        ))
        .on_press(move |s: &mut AppState| on_press(s))
}

fn flat_bar(content: El) -> El {
    row()
        .gap(3.0)
        .center_y()
        .padding(4.0)
        .radius(3.0)
        .fill(glass())
        .border(1.0, glass_border())
        .shadow(2.0, 10.0, Color::srgb(0x0b1119).alpha(0.24))
        .child(content)
}

/* -------------------------------------------------------------------------- */
/* Left browser                                                               */
/* -------------------------------------------------------------------------- */

pub fn scenario_list(s: &AppState, _for_atlas: bool) -> El {
    let mut list = col().w_full().gap(1.0);
    for sc in &SCENARIOS {
        let active = s.scenario_id == sc.id;
        let id = sc.id;
        let colr = evidence_color(sc.tier);
        let tier = sc.tier.label();
        list = list.child(
            el()
                .key(format!("sc-{}", sc.id.as_str()))
                .role("button")
                .focusable(true)
                .w_full()
                .h(24.0)
                .px(5.0)
                .center_y()
                .gap(6.0)
                .radius(2.0)
                .fill(if active { CARD_HI } else { Color::TRANSPARENT })
                .hover_fill(CARD_HI)
                .child(el().size(5.0, 5.0).radius(1.0).fill(colr))
                .child(
                    txt(
                        sc.short_title,
                        9.8,
                        if active { 650.0 } else { 500.0 },
                        if active { ACCENT_INK } else { PANEL_TEXT },
                    )
                    .grow(1.0)
                    .min_w(0.0),
                )
                .child(txt(tier, 7.6, 600.0, colr.alpha(0.9)))
                .on_press(move |s: &mut AppState| s.set_scenario(id)),
        );
    }
    list
}

fn search_box(s: &AppState) -> El {
    text_input(&s.search, TextStyle::new(10.6, 450.0))
        .key("anatomy-search")
        .label("Search structures")
        .placeholder("Search structures, tags, clinical…", DIM)
        .single_line()
        .w_full()
        .h(28.0)
        .padding(7.0)
        .radius(2.0)
        .fill(CARD)
        .border(1.0, BORDER)
        .color(TEXT)
        .on_edit(|s: &mut AppState| &mut s.search)
}

fn systems_list(s: &AppState) -> El {
    let mut list = col().w_full().gap(0.0);
    for (idx, sys) in SYSTEMS.iter().enumerate() {
        let on = s.system_visible[idx];
        let count = STRUCTURES.iter().filter(|x| x.system == sys.id).count();
        let c = hexc(sys.color, MUTED);
        list = list.child(
            el()
                .key(format!("sys-{}", sys.id.id()))
                .role("button")
                .focusable(true)
                .w_full()
                .h(24.0)
                .px(4.0)
                .center_y()
                .gap(6.0)
                .radius(2.0)
                .fill(Color::TRANSPARENT)
                .hover_fill(CARD_HI)
                .child(el().size(6.0, 6.0).radius(1.0).fill(if on { c } else { DIM }))
                .child(
                    txt(
                        sys.name,
                        9.9,
                        550.0,
                        if on { PANEL_TEXT } else { DIM },
                    )
                    .grow(1.0)
                    .min_w(0.0),
                )
                .child(txt(format!("{count}"), 8.4, 600.0, DIM))
                .child(txt(
                    if on { "◉" } else { "○" },
                    9.6,
                    500.0,
                    if on { ACCENT } else { DIM },
                ))
                .on_press(move |s: &mut AppState| s.toggle_system(idx)),
        );
    }
    list
}

fn structures_list(s: &AppState) -> El {
    let matched = visible_structures(&s.search.text);
    let mut list = col().w_full().gap(0.0);
    for st in matched {
        let selected = s.selected == Some(st.id);
        let sys_on = s.system_visible[st.system as usize];
        let struct_on = !s.hidden.contains(&st.id);
        let id = st.id;
        let dot = hexc(st.color, MUTED);
        let name_color = if !sys_on || !struct_on {
            DIM
        } else if selected {
            ACCENT_INK
        } else {
            PANEL_TEXT
        };
        list = list.child(
            row()
                .key(format!("st-{}", st.id))
                .w_full()
                .min_w(0.0)
                .h(23.0)
                .gap(1.0)
                .center_y()
                .radius(2.0)
                .fill(if selected { CARD_HI } else { Color::TRANSPARENT })
                .child(
                    el()
                        .key("vis")
                        .role("button")
                        .focusable(true)
                        .size(20.0, 20.0)
                        .center()
                        .radius(2.0)
                        .hover_fill(CARD_HI)
                        .child(txt(
                            if struct_on { "◉" } else { "○" },
                            9.6,
                            500.0,
                            if struct_on { ACCENT } else { DIM },
                        ))
                        .on_press(move |s: &mut AppState| s.toggle_structure_visibility(id)),
                )
                .child(
                    el()
                        .key("main")
                        .role("button")
                        .focusable(true)
                        .grow(1.0)
                        .min_w(0.0)
                        .h(23.0)
                        .pl(2.0)
                        .pr(3.0)
                        .center_y()
                        .gap(5.0)
                        .radius(2.0)
                        .hover_fill(CARD_HI)
                        .child(
                            el()
                                .size(5.0, 5.0)
                                .radius(1.0)
                                .fill(if sys_on && struct_on { dot } else { DIM }),
                        )
                        .child(
                            txt(st.name, 9.8, if selected { 650.0 } else { 500.0 }, name_color)
                                .grow(1.0)
                                .min_w(0.0)
                                .single_line(),
                        )
                        .child(txt(st.system.short(), 7.6, 500.0, DIM))
                        .on_press(move |s: &mut AppState| s.select_structure(Some(id))),
                ),
        );
    }
    list
}

/// Focus modes make the internal "guts", the five ocular circulations and the neural pathway
/// one click away instead of hiding them inside a flat toggle list.
fn focus_modes(s: &AppState) -> El {
    let all_standard = s.system_visible == [true; 6];
    let overview = all_standard && s.cutaway < 0.03 && s.explode < 0.03 && s.camera == CameraPreset::Home;
    let guts = all_standard && s.cutaway > 0.15 && s.camera == CameraPreset::Cutaway;
    let blood_vis = [true, true, false, false, true, false];
    let nerves_vis = [false, false, false, false, true, false];
    let blood = s.system_visible == blood_vis && s.camera == CameraPreset::Cutaway;
    let nerves = s.system_visible == nerves_vis && s.camera == CameraPreset::Pathway;
    let mk = |label: &'static str, active: bool, f: fn(&mut AppState)| -> El {
        button(label, active, f).w_full()
    };
    col()
        .w_full()
        .gap(4.0)
        .child(block_title("FOCUS · GUTS · BLOOD SUPPLY · NERVES"))
        .child(
            el()
                .w_full()
                .min_w(0.0)
                .auto_fit_columns(92.0)
                .gap(4.0)
                .child(mk("ALL ANATOMY", overview, |s| {
                    s.system_visible = [true; 6];
                    s.hidden.clear();
                    s.isolate = false;
                    s.set_explode(0.0);
                    s.set_cutaway(0.0);
                    s.set_camera(CameraPreset::Home);
                    s.selected = None;
                }))
                .child(mk("GUTS · CUTAWAY", guts, |s| {
                    s.system_visible = [true; 6];
                    s.hidden.clear();
                    s.isolate = false;
                    s.set_explode(0.0);
                    s.set_cutaway(0.62);
                    s.set_camera(CameraPreset::Cutaway);
                    s.selected = None;
                }))
                .child(mk("BLOOD SUPPLY", blood, |s| {
                    s.system_visible = [true, true, false, false, true, false];
                    s.hidden.clear();
                    s.isolate = false;
                    s.set_explode(0.0);
                    s.set_cutaway(0.58);
                    s.set_camera(CameraPreset::Cutaway);
                    s.selected = None;
                }))
                .child(mk("NERVES · V1", nerves, |s| {
                    s.system_visible = [false, false, false, false, true, false];
                    s.hidden.clear();
                    s.isolate = false;
                    s.set_explode(0.0);
                    s.set_cutaway(0.0);
                    s.set_camera(CameraPreset::Pathway);
                    s.selected = None;
                })),
        )
}

fn atlas_left(s: &AppState, m: &Metrics) -> El {
    if !m.left_open {
        return panel_rail(m.left_rail_x(), 8.0, "Open anatomy browser", true);
    }
    let body = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .padding(8.0)
        .gap(8.0)
        .child(search_box(s))
        .child(focus_modes(s))
        .child(rule_line())
        .child(
            col()
                .w_full()
                .gap(2.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(block_title("SYSTEMS"))
                        .child(
                            row()
                                .gap(8.0)
                                .child(
                                    txt("all", 8.6, 600.0, ACCENT_INK)
                                        .role("button")
                                        .focusable(true)
                                        .on_press(|s: &mut AppState| s.set_all_systems(true)),
                                )
                                .child(
                                    txt("none", 8.6, 600.0, MUTED)
                                        .role("button")
                                        .focusable(true)
                                        .on_press(|s: &mut AppState| s.set_all_systems(false)),
                                ),
                        ),
                )
                .child(systems_list(s)),
        )
        .child(rule_line())
        .child(
            col()
                .w_full()
                .gap(2.0)
                .child(block_title(format!(
                    "STRUCTURES · {} / {}",
                    visible_structures(&s.search.text).len(),
                    STRUCTURES.len()
                )))
                .child(structures_list(s)),
        )
        .child(rule_line())
        .child(
            col()
                .w_full()
                .gap(2.0)
                .child(block_title("PATHOPHYSIOLOGY OVERLAYS"))
                .child(scenario_list(s, true)),
        )
        .child(note(
            "Right eye · 1 unit = 1 mm · procedural SDF anatomy. Click a structure or its 3D label to inspect it; ◉ toggles visibility.",
            MUTED,
        ));
    let right = row()
        .gap(4.0)
        .center_y()
        .child(badge(format!("{}", STRUCTURES.len()), ACCENT));
    flat_panel(
        m.left_x(),
        8.0,
        m.left_w,
        m.panel_h(),
        "ANATOMY BROWSER",
        Some(right),
        Some(true),
        body,
    )
}

/* -------------------------------------------------------------------------- */
/* Right inspector                                                            */
/* -------------------------------------------------------------------------- */

fn anatomy_fact_row(k: &'static str, v: &'static str) -> El {
    row()
        .w_full()
        .justify_between()
        .gap(6.0)
        .py(2.5)
        .border_sides([0.0, 0.0, 1.0, 0.0], BORDER.alpha(0.5))
        .child(txt(k, 9.4, 450.0, MUTED))
        .child(txt(v, 9.4, 600.0, PANEL_TEXT))
}

fn structure_card(s: &AppState) -> El {
    let Some(id) = s.selected else {
        return col()
            .w_full()
            .gap(8.0)
            .child(panel_head("INSPECTOR", "Right eye · 24 mm globe"))
            .child(lead("Procedural anatomy generated in millimetres by a signed-distance-field shader running through Rune on WebGPU. Drag the stage to orbit, scroll to zoom, and click any structure or label to inspect it."))
            .child(
                col()
                    .w_full()
                    .gap(2.0)
                    .child(block_title("AT A GLANCE · POPULATION-AVERAGE ADULT EYE"))
                    .child(anatomy_fact_row("Axial length", "≈ 24 mm"))
                    .child(anatomy_fact_row("Cornea / total power", "≈ 43 D / 60 D"))
                    .child(anatomy_fact_row("Lens (relaxed)", "≈ 19 D, biconvex"))
                    .child(anatomy_fact_row("Vitreous cavity", "≈ 4 mL, ~16 mm long"))
                    .child(anatomy_fact_row("Optic nerve", "≈ 1.5–1.7 mm Ø, ~40 mm"))
                    .child(anatomy_fact_row("Retinal vessels", "CRA/CRV at disc, arcades")),
            )
            .child(
                col()
                    .w_full()
                    .gap(4.0)
                    .child(block_title("TRY THIS"))
                    .child(bullet("Scroll / pinch to zoom in and out; drag to orbit. Use − / + / Fit on the view bar.", ACCENT))
                    .child(bullet("Cutaway slider — carves the globe to expose lens, ciliary body, vitreous cavity, retina and optic nerve.", ACCENT))
                    .child(bullet("Explode slider — separates cornea, iris, lens, ciliary body and zonules along the optical axis.", ACCENT))
                    .child(bullet("Fundus camera — looks from inside the vitreous at disc, macula, fovea and arcuate vessels.", ACCENT))
                    .child(bullet("Light slider — constricts the pupil; accommodation thickens the lens.", ACCENT))
                    .child(bullet("Ray-traced toggle — heavier real-time reflections and soft shadows; turn off any time with R.", ACCENT)),
            )
            .child(note(
                "Educational visualization only — not a medical device and not a diagnosis.",
                GOLD,
            ));
    };
    let Some(st) = structure(id) else { return col() };
    let sys = &SYSTEMS[st.system as usize];
    let hidden = s.hidden.contains(&st.id);
    let dot = hexc(st.color, MUTED);
    let scenario_join = st.scenario_tags.join(" · ");
    let tags_join = st.tags.join(" · ");
    let mut card = col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .gap(8.0)
                .items_start()
                .child(col().grow(1.0).min_w(0.0).gap(2.0).child(eyebrow(sys.name)).child(section_title(st.name).wrap()))
                .child(el().size(10.0, 10.0).mt(3.0).radius(2.0).fill(dot)),
        )
        .child(txt(st.dimensions, 9.8, 600.0, ACCENT_INK).w_full().wrap())
        .child(lead(st.description))
        .child(
            col()
                .w_full()
                .gap(4.0)
                .padding(8.0)
                .radius(2.0)
                .fill(INSET)
                .border(1.0, BORDER)
                .child(block_title("CLINICAL RELEVANCE"))
                .child(para(st.clinical, 10.5, PANEL_TEXT)),
        )
        .child(note(format!("Tags · {tags_join}"), MUTED));
    if !scenario_join.is_empty() {
        card = card.child(note(format!("Appears in · {scenario_join}"), BLUE));
    }
    card = card.child(
        row()
            .w_full()
            .gap(4.0)
            .flex_wrap()
            .child(button("Focus camera", false, move |s: &mut AppState| {
                let preset = focus_preset_for(id);
                s.set_camera(preset);
            }))
            .child(button(
                if s.isolate { "Isolate ✓" } else { "Isolate" },
                s.isolate,
                |s: &mut AppState| s.isolate = !s.isolate,
            ))
            .child(button(
                if hidden { "Show" } else { "Hide" },
                false,
                move |s: &mut AppState| s.toggle_structure_visibility(id),
            )),
    );
    card
}

fn scenario_card(s: &AppState) -> El {
    let sc = s.scenario();
    let colr = evidence_color(sc.tier);
    let mut anatomy_chips = row().w_full().gap(4.0).flex_wrap();
    for a in sc.anatomy {
        let aid = *a;
        if let Some(st) = structure(aid) {
            anatomy_chips = anatomy_chips.child(
                el()
                    .key(format!("anat-{}", aid))
                    .role("button")
                    .focusable(true)
                    .h(21.0)
                    .px(6.0)
                    .center()
                    .radius(2.0)
                    .fill(CARD)
                    .border(1.0, BORDER)
                    .hover_fill(CARD_HI)
                    .hover_border(ACCENT.alpha(0.5))
                    .child(txt(st.name, 9.0, 500.0, PANEL_TEXT))
                    .on_press(move |s: &mut AppState| {
                        s.set_mode(Mode::Atlas);
                        s.select_structure(Some(aid));
                    }),
            );
        }
    }
    let mut legend = col().w_full().gap(2.0);
    for item in sc.legend {
        legend = legend.child(
            row()
                .gap(5.0)
                .center_y()
                .child(el().size(6.0, 6.0).radius(1.0).fill(hexc(item.color, MUTED)))
                .child(flex_para(item.label, 9.2, PANEL_TEXT)),
        );
    }
    let mut caveats = col().w_full().gap(4.0);
    for c in sc.caveats {
        caveats = caveats.child(bullet(*c, GOLD));
    }
    let mut tests = col().w_full().gap(4.0);
    for t in sc.next_tests {
        tests = tests.child(bullet(*t, ACCENT));
    }
    let mut card = col()
        .w_full()
        .gap(8.0)
        .child(
            col()
                .w_full()
                .gap(3.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .gap(6.0)
                        .center_y()
                        .child(eyebrow("ACTIVE PATHOPHYSIOLOGY"))
                        .child(badge(sc.tier.label(), colr)),
                )
                .child(txt(sc.title, 14.0, 650.0, TEXT).w_full().wrap()),
        )
        .child(lead(sc.summary))
        .child(
            col()
                .w_full()
                .gap(3.0)
                .child(block_title("MECHANISM · HOW THE FIELD CHANGES"))
                .child(para(sc.mechanism, 10.6, PANEL_TEXT)),
        )
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(block_title("ANATOMY INVOLVED"))
                .child(anatomy_chips),
        )
        .child(col().w_full().gap(3.0).child(block_title("MODEL LEGEND")).child(legend))
        .child(
            col()
                .w_full()
                .gap(4.0)
                .padding(8.0)
                .radius(2.0)
                .fill(GOLD_BG.alpha(0.7))
                .border(1.0, GOLD.alpha(0.25))
                .child(block_title("CAVEATS & UNCERTAINTY"))
                .child(caveats),
        );
    if !sc.next_tests.is_empty() {
        card = card
            .child(col().w_full().gap(4.0).child(block_title("WHAT WOULD TEST IT")).child(tests));
    }
    card = card
        .child(note(
            format!(
                "Evidence tier: {} · deterministic field engine · educational model, not a diagnosis.",
                sc.tier.label()
            ),
            colr,
        ))
        .child(
            el()
                .role("button")
                .focusable(true)
                .w_full()
                .h(25.0)
                .center()
                .radius(2.0)
                .fill(CARD_HI)
                .border(1.0, ACCENT.alpha(0.35))
                .hover_fill(ACCENT_DIM)
                .child(txt("Open in Vision Lab →", 9.8, 650.0, ACCENT_INK))
                .on_press(|s: &mut AppState| s.set_mode(Mode::Vision)),
        );
    card
}

fn atlas_right(s: &AppState, m: &Metrics) -> El {
    if !m.right_open {
        return panel_rail(m.right_rail_x(), 8.0, "Open inspector", false);
    }
    let body = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .padding(10.0)
        .gap(10.0)
        .child(structure_card(s))
        .child(rule_line())
        .child(scenario_card(s));
    let badge_el = if let Some(id) = s.selected {
        structure(id)
            .map(|st| badge(st.system.short(), ACCENT))
            .unwrap_or_else(|| badge("EYE", ACCENT))
    } else {
        badge("EYE", ACCENT)
    };
    flat_panel(
        m.right_x(),
        8.0,
        m.right_w,
        m.panel_h(),
        "INSPECTOR",
        Some(badge_el),
        Some(false),
        body,
    )
}

/* -------------------------------------------------------------------------- */
/* Stage overlays: viewport controls, labels, instruments                     */
/* -------------------------------------------------------------------------- */

fn camera_bar(s: &AppState, center_w: f32) -> El {
    let two_rows = center_w < 424.0;
    let btn = |preset: CameraPreset, active: bool| -> El {
        stage_btn(preset.label(), active, move |s: &mut AppState| s.set_camera(preset))
    };
    if two_rows {
        let mut r1 = row().gap(3.0).center_y();
        let mut r2 = row().gap(3.0).center_y();
        for (i, preset) in CameraPreset::ALL.into_iter().enumerate() {
            let b = btn(preset, s.camera == preset);
            if i < 4 {
                r1 = r1.child(b);
            } else {
                r2 = r2.child(b);
            }
        }
        flat_bar(col().gap(3.0).child(r1).child(r2))
    } else {
        let mut r = row().gap(3.0).center_y();
        for preset in CameraPreset::ALL {
            r = r.child(btn(preset, s.camera == preset));
        }
        flat_bar(r)
    }
}

fn view_bar(s: &AppState, center_w: f32) -> El {
    let show_quality = center_w >= 600.0;
    let mut r = row().gap(3.0).center_y();
    r = r
        .child(stage_btn("Labels", s.labels, |s: &mut AppState| { s.toggle_labels(); }))
        .child(stage_btn("Auto-rotate", s.auto_rotate, |s: &mut AppState| {
            s.auto_rotate = !s.auto_rotate;
        }))
        .child(stage_btn("Isolate", s.isolate, |s: &mut AppState| {
            s.isolate = !s.isolate;
        }))
        .child(el().size(1.0, 13.0).fill(BORDER))
        .child(stage_btn("−", false, |s: &mut AppState| s.zoom_by(1.0 / 1.18)))
        .child(
            txt(format!("{:.0}%", s.zoom * 100.0), 8.8, 650.0, PANEL_TEXT)
                .w(34.0)
                .align(rune::Align::Center),
        )
        .child(stage_btn("+", false, |s: &mut AppState| s.zoom_by(1.18)))
        .child(stage_btn("Fit", false, |s: &mut AppState| s.reset_zoom()));
    if show_quality {
        r = r
            .child(el().size(1.0, 13.0).fill(BORDER))
            .child(txt(
                format!(
                    "{} · {}",
                    match s.quality {
                        crate::state::Quality::Performance => "Performance",
                        crate::state::Quality::Balanced => "Balanced",
                        crate::state::Quality::Cinematic => "Cinematic",
                    },
                    if s.ray_tracing { "ray-traced" } else { "realtime" }
                ),
                8.4,
                600.0,
                if s.ray_tracing { GOLD } else { MUTED },
            ));
    }
    flat_bar(r)
}

fn sliders_bar(s: &AppState, center_w: f32) -> El {
    let cols = if center_w >= 640.0 { 5 } else { 3 };
    let rows = if cols == 5 { 1 } else { 2 };
    let inner = center_w - 16.0 - 2.0;
    let sw = slider_width(inner, cols);
    let mut content = col().w_full().gap(if rows == 1 { 2.0 } else { 6.0 });
    let cut = slider(
        "sl-cut", "Cutaway", s.cutaway, 0.0, 1.0, format!("{:.0}%", s.cutaway * 100.0), sw,
        |s| s.cutaway, |s, v| s.set_cutaway(v),
    );
    let exp = slider(
        "sl-exp", "Explode", s.explode, 0.0, 1.0, format!("{:.0}%", s.explode * 100.0), sw,
        |s| s.explode, |s, v| s.set_explode(v),
    );
    let light = slider(
        "sl-light", "Light · pupil", s.light, 0.0, 1.0, format!("{:.0}%", s.light * 100.0), sw,
        |s| s.light, |s, v| s.set_light(v),
    );
    let acc = slider(
        "sl-acc", "Accommodation", s.accommodation, 0.0, 1.0, format!("{:.0}%", s.accommodation * 100.0), sw,
        |s| s.accommodation, |s, v| s.set_accommodation(v),
    );
    let flow = slider(
        "sl-flow", "Blood flow pulse", s.flow, 0.0, 1.0, format!("{:.0}%", s.flow * 100.0), sw,
        |s| s.flow, |s, v| s.set_flow(v),
    );
    if rows == 1 {
        content = content.child(
            row().w_full().gap(12.0).items_start().child(cut).child(exp).child(light).child(acc).child(flow),
        );
    } else {
        let pupil = col()
            .w(sw)
            .gap(2.0)
            .child(
                row()
                    .w(sw)
                    .justify_between()
                    .center_y()
                    .child(txt("Pupil diameter", 9.4, 500.0, MUTED))
                    .child(txt(format!("{:.1} mm", 2.0 * pupil_radius_for_light(s.light)), 9.4, 650.0, TEXT)),
            )
            .child(
                row()
                    .w(sw)
                    .h(18.0)
                    .gap(5.0)
                    .center_y()
                    .child(el().size(5.0, 5.0).radius(1.0).fill(ACCENT))
                    .child(txt("Scroll to zoom · drag to orbit", 8.2, 500.0, MUTED).single_line()),
            );
        content = content
            .child(row().w_full().gap(12.0).items_start().child(cut).child(exp).child(light))
            .child(row().w_full().gap(12.0).items_start().child(acc).child(flow).child(pupil));
    }
    flat_bar(col().gap(0.0).child(content))
}

fn labels_overlay(s: &AppState, m: &Metrics, aspect: f32) -> El {
    let (w, h) = (m.w, m.main_h);
    let mut layer = el().key("atlas-labels").absolute(0.0, 0.0).w(w).h(h);
    if !s.labels || s.camera == CameraPreset::Fundus {
        return layer;
    }
    let x_min = m.center_x + 4.0;
    let x_max = m.center_x + m.center_w - 4.0;
    let y_min = 94.0;
    let y_max = h - if m.center_w >= 640.0 { 82.0 } else { 120.0 };
    let vascular_focus = s.system_visible == [true, true, false, false, true, false];
    let cfg = camera_cfg(
        s.camera,
        s.orbit_yaw,
        s.orbit_pitch,
        s.explode,
        s.zoom,
    );
    let pathway_view = (cfg.view_mode - 2.0).abs() < 0.5;
    let cam_dir = [
        cfg.yaw.sin() * cfg.pitch.cos(),
        cfg.pitch.sin(),
        cfg.yaw.cos() * cfg.pitch.cos(),
    ];
    let mut candidates: Vec<&'static oculum_core::AnatomyStructure> = STRUCTURES.iter().collect();
    candidates.sort_by_key(|st| st.label_priority);
    let mut placed: Vec<(f32, f32, &'static oculum_core::AnatomyStructure)> = Vec::new();
    for st in candidates {
        if !s.structure_visible(st.id) {
            continue;
        }
        let always = s.selected == Some(st.id) || s.hovered == Some(st.id);
        if vascular_focus && st.system != SystemId::Vascular && st.id != "optic-nerve" && !always {
            continue;
        }
        let wanted = if pathway_view {
            matches!(st.id, "visual-pathway" | "v1" | "optic-nerve" | "short-ciliary-nerves" | "retina")
        } else if vascular_focus {
            true
        } else {
            st.label_priority <= 27
        };
        if !wanted && !always {
            continue;
        }
        let Some(anchor) = anchor_for(st.id, s.explode) else { continue };
        if !pathway_view {
            let l = (anchor[0] * anchor[0] + anchor[1] * anchor[1] + anchor[2] * anchor[2]).sqrt().max(1e-3);
            let facing = (anchor[0] * cam_dir[0] + anchor[1] * cam_dir[1] + anchor[2] * cam_dir[2]) / l;
            let facing_min = if vascular_focus && st.system == SystemId::Vascular { -1.0 } else { 0.16 };
            if facing < facing_min && !always {
                continue;
            }
        }
        let Some((px0, py0)) = project_point(&cfg, aspect, anchor, w, h) else { continue };
        // Screen-space offsets spread dense labels (cutaway, pathway) without needing leader lines.
        let (ox, oy) = match st.id {
            "cornea" => (36.0, -34.0),
            "tear-film" => (34.0, -52.0),
            "limbus" => (52.0, 18.0),
            "sclera" => (-42.0, -30.0),
            "iris" => (-48.0, -18.0),
            "pupil" => (-30.0, 26.0),
            "lens" => (46.0, 8.0),
            "ciliary-body" => (-58.0, 22.0),
            "zonules" => (-48.0, 44.0),
            "retina" => (60.0, -34.0),
            "macula" => (44.0, 28.0),
            "fovea" => (26.0, 46.0),
            "rpe" => (-58.0, 34.0),
            "choroid" => (62.0, -14.0),
            "optic-disc" => (46.0, -38.0),
            "optic-nerve" => (40.0, 22.0),
            "retinal-arteries" => (46.0, -48.0),
            "retinal-veins" => (48.0, 28.0),
            "central-retinal-vessels" => (-54.0, 34.0),
            "posterior-ciliary-arteries" => (-56.0, 16.0),
            "vortex-veins" => (56.0, -30.0),
            "episcleral-vessels" => (-58.0, -30.0),
            "extraocular-muscles" => (52.0, -26.0),
            "visual-pathway" => (64.0, -36.0),
            "v1" => (78.0, -64.0),
            "short-ciliary-nerves" => (-72.0, 48.0),
            _ => (0.0, 0.0),
        };
        let px = px0 + ox;
        let py = py0 + oy;
        if px < x_min || py < y_min || px > x_max || py > y_max {
            continue;
        }
        if !always && placed.len() >= 7 {
            continue;
        }
        if !always && placed.iter().any(|(qx, qy, _)| (px - qx).hypot(py - qy) < 58.0) {
            continue;
        }
        placed.retain(|(_, _, qst)| qst.id != st.id);
        if always {
            placed.retain(|(qx, qy, _)| (px - qx).hypot(py - qy) >= 58.0);
        }
        placed.push((px, py, st));
    }
    for (px, py, st) in placed {
        let selected = s.selected == Some(st.id);
        let hovered = s.hovered == Some(st.id);
        let dot = hexc(st.color, MUTED);
        let est_w = st.name.chars().count() as f32 * 4.8 + 25.0;
        let wx = (px - est_w * 0.5).clamp(x_min, (x_max - est_w).max(x_min));
        let wy = (py - 10.0).clamp(y_min, (y_max - 20.0).max(y_min));
        let chip = el()
            .key(format!("lbl-{}", st.id))
            .role("button")
            .focusable(true)
            .absolute(wx, wy)
            .h(19.0)
            .px(5.0)
            .center_y()
            .gap(4.0)
            .radius(2.0)
            .fill(if selected {
                Color::srgb(0xe2f2fb).alpha(0.98)
            } else if hovered {
                Color::srgb(0xfff5e2).alpha(0.98)
            } else {
                Color::srgb(0xf8fafc).alpha(0.93)
            })
            .border(
                1.0,
                if selected {
                    ACCENT
                } else if hovered {
                    GOLD
                } else {
                    Color::srgb(0xb7c5d2).alpha(0.9)
                },
            )
            .child(el().size(4.0, 4.0).radius(1.0).fill(dot))
            .child(txt(
                st.name,
                8.8,
                if selected { 650.0 } else { 550.0 },
                if selected { ACCENT_INK } else { TEXT },
            ))
            .on_press(move |s: &mut AppState| s.select_structure(Some(st.id)))
            .on_hover_change(move |s: &mut AppState, inside: bool, tx: &mut Tx| {
                if inside {
                    s.hovered = Some(st.id);
                } else if s.hovered == Some(st.id) {
                    s.hovered = None;
                }
                tx.instant();
            });
        layer = layer.child(chip);
    }
    layer
}

/// Animated first-load overlay shown while the procedural eye shader pipeline is compiling.
/// `cx.shader_status` wakes this view automatically when the pipeline settles.
fn loading_overlay(s: &AppState, m: &Metrics, failed: bool) -> El {
    let w = m.center_w.min(360.0).max(210.0);
    let card_w = (w - 16.0).max(180.0);
    let track_w = (card_w - 28.0).max(120.0);
    let phase = (s.shader_time * 0.85).fract();
    let seg_w = track_w * 0.34;
    let seg_x = phase * (track_w - seg_w);
    let dots = match ((s.shader_time * 2.2) as i32) % 3 {
        0 => "·  ",
        1 => "·· ",
        _ => "···",
    };
    let card = col()
        .w(card_w)
        .padding(13.0)
        .gap(8.0)
        .radius(3.0)
        .fill(glass())
        .border(1.0, if failed { RED.alpha(0.6) } else { glass_border() })
        .shadow(4.0, 18.0, Color::srgb(0x0b1119).alpha(0.35))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(el().size(22.0, 22.0).radius(2.0).fill(ACCENT).center().child(
                    el().size(8.0, 8.0).radius(4.0).border(1.6, Color::WHITE),
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(txt(
                            if failed { "3D shader unavailable".to_string() } else { format!("Compiling 3D eye {}", dots) },
                            11.6,
                            650.0,
                            if failed { RED } else { TEXT },
                        ))
                        .child(txt(
                            if failed { "WebGPU pipeline could not start in this browser" } else { "Procedural SDF anatomy · WebGPU" },
                            8.8,
                            500.0,
                            MUTED,
                        )),
                ),
        );
    if failed {
        return el()
            .absolute(m.center_x, 8.0)
            .w(m.center_w)
            .h(m.panel_h())
            .fill(STAGE)
            .center()
            .child(
                card.child(para(
                    "Try a current Chromium-based browser with WebGPU enabled, or reload the page. The rest of the app still works without the 3D shader.",
                    9.6,
                    PANEL_TEXT,
                )),
            );
    }
    el()
        .key("atlas-loading-overlay")
        .absolute(m.center_x, 8.0)
        .w(m.center_w)
        .h(m.panel_h())
        .fill(STAGE)
        .center()
        .child(
            card.child(
                col()
                    .w_full()
                    .gap(6.0)
                    .child(
                        el()
                            .w(track_w)
                            .h(4.0)
                            .radius(2.0)
                            .fill(Color::srgb(0x22303f))
                            .child(
                                el()
                                    .absolute(seg_x, 0.0)
                                    .w(seg_w)
                                    .h(4.0)
                                    .radius(2.0)
                                    .fill(ACCENT),
                            ),
                    )
                    .child(
                        row()
                            .w(track_w)
                            .justify_between()
                            .center_y()
                            .child(txt("WebAssembly + field engine · ready", 8.2, 600.0, GREEN))
                            .child(txt("GPU pipeline", 8.2, 650.0, ACCENT_INK)),
                    )
                    .child(para(
                        "First load compiles the procedural eye, vessel and lighting shaders for your GPU. The pipeline is cached after this.",
                        9.0,
                        MUTED,
                    )),
            ),
        )
}

fn atlas_stage(s: &AppState, cx: &mut Cx<AppState>, m: &Metrics) -> El {
    let aspect = (m.w / m.main_h.max(1.0)).clamp(0.35, 3.0);
    let spec = ShaderSpec::new(crate::eye_shader::EYE_WGSL);
    let shader_state = cx.shader_status(&spec);
    let shader = eye_shader(s, aspect);
    let mut host = el()
        .key("atlas-host")
        .w_full()
        .h_full()
        .fill(STAGE)
        .on_wheel(|s: &mut AppState, ev: WheelEvent, tx: &mut Tx| {
            // Rune reports positive dy/ticks as "wheel up" (content moved down), which is
            // the natural zoom-in direction. Pixel-precise trackpad deltas scale smoothly;
            // notched wheels step about 15% per line.
            let raw = if ev.dy.abs() > 0.01 { ev.dy } else { ev.dx };
            if raw.abs() < 0.001 && ev.ticks.is_none() {
                return false;
            }
            let amount = if let Some(t) = ev.ticks {
                if t.abs() > 1e-4 { t * 0.16 } else if ev.precise { raw * 0.0012 } else { raw.signum() * 0.16 }
            } else if ev.precise {
                raw * 0.0012
            } else {
                raw.signum() * 0.16
            };
            if amount.abs() < 1e-5 {
                return false;
            }
            s.zoom_by(amount.exp());
            tx.instant();
            true
        })
        .on_magnify(|s: &mut AppState, ev: MagnifyEvent, tx: &mut Tx| {
            if ev.delta.abs() < 1e-5 {
                return false;
            }
            s.zoom_by((1.0_f32 + ev.delta).clamp(0.6_f32, 1.4_f32));
            tx.instant();
            true
        })
        .child(
            el()
                .key("atlas-view")
                .w_full()
                .h_full()
                .fill(STAGE)
                .shader(shader)
                .on_drag(move |s: &mut AppState, d: &mut Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        s.drag_yaw = s.orbit_yaw;
                        s.drag_pitch = s.orbit_pitch;
                    }
                    Phase::Move => {
                        let fundus = s.camera == CameraPreset::Fundus;
                        let sens = if fundus { 0.004 } else { 0.008 };
                        s.orbit_yaw = s.drag_yaw - d.dx * sens;
                        s.orbit_pitch = s.drag_pitch + d.dy * 0.006;
                        if fundus {
                            s.orbit_yaw = s.orbit_yaw.clamp(-0.75, 0.75);
                            s.orbit_pitch = s.orbit_pitch.clamp(-0.55, 0.55);
                        } else {
                            s.orbit_pitch = s.orbit_pitch.clamp(-1.2, 1.2);
                        }
                        tx.instant();
                    }
                    Phase::Up => {
                        if d.dx.abs() + d.dy.abs() < 5.0 {
                            let a = (d.w / d.h.max(1.0)).clamp(0.35, 3.0);
                            s.selected = pick_structure(s, a, d.w, d.h, d.x, d.y);
                        }
                    }
                })
        )
        .child(labels_overlay(s, m, aspect));
    let two_cam_rows = m.center_w < 424.0;
    let view_y = 8.0 + if two_cam_rows { 55.0 } else { 29.0 };
    let bar_rows = if m.center_w >= 640.0 { 1.0 } else { 2.0 };
    let bar_h = if bar_rows == 1.0 { 68.0 } else { 106.0 };
    let bar_y = (m.main_h - 10.0 - bar_h).max(view_y + 34.0);
    // Small technical status chip (top-left of the centre column, below the view bar).
    let status = row()
        .gap(5.0)
        .center_y()
        .padding(4.0)
        .radius(3.0)
        .fill(glass().alpha(0.92))
        .border(1.0, glass_border())
        .child(el().size(5.0, 5.0).radius(1.0).fill(ACCENT))
        .child(txt(
            format!(
                "{} · {:.1}° orbit · {:.0}% zoom",
                s.camera.label(),
                (s.orbit_yaw.to_degrees()).abs(),
                s.zoom * 100.0
            ),
            8.2,
            550.0,
            MUTED,
        ));
    let instruments = col()
        .absolute(m.center_x, bar_y)
        .w(m.center_w)
        .child(sliders_bar(s, m.center_w));
    // `atlas-host` fills the main stack (below the top bar); all overlay coordinates are local to
    // it, so they share the same origin as the side panels and the stage shader.
    host = host
        .child(
            row()
                .absolute(m.center_x, 8.0)
                .w(m.center_w)
                .justify_center()
                .child(camera_bar(s, m.center_w)),
        )
    .child(
        row()
            .absolute(m.center_x, view_y)
            .w(m.center_w)
            .justify_center()
            .child(view_bar(s, m.center_w)),
    )
    .child(
        row()
            .absolute(m.center_x, 8.0 + if two_cam_rows { 86.0 } else { 58.0 })
            .w(m.center_w)
            .justify_center()
            .child(status),
    )
    .child(instruments);
    if shader_state == ShaderStatus::Pending || shader_state == ShaderStatus::Failed {
        host = host.child(loading_overlay(s, m, shader_state == ShaderStatus::Failed));
    }
    host
}

pub fn panels(s: &AppState, cx: &mut Cx<AppState>, m: &Metrics) -> (El, El, El) {
    (atlas_left(s, m), atlas_stage(s, cx, m), atlas_right(s, m))
}
