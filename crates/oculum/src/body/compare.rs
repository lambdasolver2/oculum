//! Pair selection and spatial relations in the reference model.
use super::*;

pub(super) fn toggle(b: &mut Body) {
    b.compare_mode = !b.compare_mode;
    b.compare = if b.compare_mode {
        b.selected.take()
    } else {
        None
    };
    b.listing = false;
    b.resources = false;
    b.tools = false;
    b.pair_search = TextEdit::new("");
}

pub(super) fn choose(b: &mut Body, id: usize) {
    if b.compare.is_none() {
        b.compare = Some(id);
    } else if b.compare != Some(id) {
        b.selected = Some(id);
    }
    b.pair_search = TextEdit::new("");
}

fn centre(p: &Part) -> [f32; 3] {
    [0, 1, 2].map(|i| (p.bounds[0][i] + p.bounds[1][i]) * 500.)
}

pub(super) fn panel(b: &Body) -> El {
    let mut list = col()
        .w_full()
        .gap(10.)
        .padding(5.)
        .child(heading("COMPARE", |s| toggle(&mut s.body)));
    for (first, id, label, ink) in [
        (true, b.compare, "1st structure…", GOLD),
        (false, b.selected, "2nd structure…", Color::srgb(0x71d6ff)),
    ] {
        let name = id.map_or(label, |i| catalog().parts[i].name.as_str());
        list = list.child(
            row()
                .w_full()
                .min_h(46.)
                .padding(9.)
                .center_y()
                .gap(9.)
                .role("button")
                .label(name)
                .focusable(true)
                .radius(11.)
                .fill(CARD)
                .border(
                    1.,
                    if id.is_none() && first == b.compare.is_none() {
                        ink
                    } else {
                        BORDER_HI
                    },
                )
                .child(el().size(10., 10.).radius(5.).border(2., ink))
                .child(txt(name, 12., 600., TEXT).grow(1.).min_w(0.).wrap())
                .child(txt(if id.is_some() { "×" } else { "+" }, 14., 600., MUTED))
                .on_press(move |s: &mut AppState, tx: &mut Tx| {
                    if first {
                        s.body.compare = None;
                    } else {
                        s.body.selected = None;
                    }
                    tx.focus_when_shown("pair-search", true);
                }),
        );
    }
    if let (Some(a), Some(c)) = (b.compare, b.selected) {
        let (p, q) = (&catalog().parts[a], &catalog().parts[c]);
        let aligned = p.detailed() == q.detailed() && p.pack() != 25 && q.pack() != 25;
        if aligned {
            let (x, y) = (centre(p), centre(q));
            let d = [0, 1, 2].map(|i| y[i] - x[i]);
            let distance = d.iter().map(|n| n * n).sum::<f32>().sqrt();
            list=list.child(section_title(format!("{distance:.1} mm apart")))
                .child(para("Distance between the centres of the model bounds, not a surface gap or a patient measurement.",10.6,MUTED));
            for (axis, delta) in ["Left–right", "Superior–inferior", "Anterior–posterior"]
                .into_iter()
                .zip(d)
            {
                list = list.child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(txt(axis, 11., 500., PANEL_TEXT))
                        .child(txt(format!("{:.1} mm", delta.abs()), 11., 650., TEXT)),
                );
            }
        } else {
            list=list.child(lead("These structures come from separate reference models. Their coordinates are not registered."));
        }
        return list.child(
            row()
                .w_full()
                .gap(6.)
                .flex_wrap()
                .child(chip("Show pair", true, move |s| {
                    toggle(&mut s.body);
                    s.body.inspect(vec![a, c]);
                }))
                .child(chip("Swap", false, move |s| {
                    s.body.compare = Some(c);
                    s.body.selected = Some(a);
                })),
        );
    }
    list = list
        .child(para(
            "Pick two structures in the scene or search the atlas.",
            11.,
            PANEL_TEXT,
        ))
        .child(
            text_input(&b.pair_search, style(12., 500.))
                .key("pair-search")
                .label("Search for comparison")
                .placeholder("Find a structure", MUTED)
                .w_full()
                .h(36.)
                .padding(8.)
                .radius(9.)
                .fill(INSET)
                .color(TEXT)
                .single_line()
                .on_edit(|s: &mut AppState| &mut s.body.pair_search),
        );
    let query = b.pair_search.text.trim().to_lowercase();
    if !query.is_empty() {
        let mut results: Vec<_> = catalog()
            .parts
            .iter()
            .enumerate()
            .filter(|(i, p)| {
                p.primary()
                    && Some(*i) != b.compare
                    && Some(*i) != b.selected
                    && p.name.to_lowercase().contains(&query)
            })
            .collect();
        results.sort_by_key(|(_, p)| p.name.len());
        if results.is_empty() {
            list = list.child(lead("No matching structures."));
        }
        for (i, p) in results.into_iter().take(24) {
            list = list.child(
                txt(&p.name, 11., 550., TEXT)
                    .w_full()
                    .wrap()
                    .padding(7.)
                    .role("button")
                    .focusable(true)
                    .hover_fill(CARD_HI)
                    .on_press(move |s: &mut AppState| choose(&mut s.body, i)),
            );
        }
    }
    list
}
