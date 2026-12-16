use super::*;
use rune::Runtime;

fn desktop<const W: usize>() -> Runtime<AppState> {
    let mut rt = Runtime::new(
        AppState::new(),
        |s, cx| view(s, cx, W as f32, 900.),
        (W as f32, 900.),
        rune::Env::new(true, 1.),
    );
    rt.frame(0.);
    rt
}
fn rect(rt: &Runtime<AppState>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing {key}"))
        .rect
}
#[test]
fn system_panel_stays_anchored_across_eye_scales(){
    for (width,height) in [(860.,640.),(1440.,900.)]{
        let mut rt=Runtime::new(AppState::new(),crate::view,(width,height),rune::Env::new(true,1.));
        rt.frame(0.);
        rt.settle_all();
        rt.frame(0.);
        let bounds=rect(&rt,"systems-panel");
        let search=rect(&rt,"system-search");
        for name in ["Eye","Cells","Whole eye","Skeleton"] {
            rt.click_by_role_in("systems-panel","button",name);
            rt.settle_all();
            rt.frame(0.);
            let panel=rect(&rt,"systems-panel");
            assert_eq!(panel[..3],bounds[..3],"{name} anchor and width at {width}");
            if name=="Skeleton" {
                assert_eq!(panel,bounds);
            } else {
                assert_eq!(panel[1]+panel[3],height-FOOTER_H-8.,"{name} bottom at {width}");
            }
            assert_eq!(rect(&rt,"system-search"),search,"{name} search at {width}");
        }
    }
}

#[test]
fn slice_panel_fits_arteries_and_expands_for_layers() {
    for (width, height) in [(860., 640.), (980., 768.), (1440., 1080.)] {
        let mut rt = Runtime::new(AppState::new(), crate::view, (width, height), rune::Env::new(true, 1.));
        rt.frame(0.);
        rt.settle_all();
        rt.frame(0.);
        let initial = rect(&rt, "systems-panel");
        rt.click_by_role("button", "Slice view");
        rt.frame(0.);
        rt.click_by_role_in("scene-toolbar", "button", "Arteries");
        rt.settle_all();
        rt.frame(0.);
        let panel = rect(&rt, "systems-panel");
        assert_eq!(panel[..3], initial[..3]);
        let content = rect(&rt, "system-browser");
        assert_eq!(panel[3], (content[3] + 28.).ceil().min(height - 96.), "content fit at {width}");
        assert!(panel[0] + panel[2] <= rect(&rt, "scene-gesture-pill")[0], "hint overlaps at {width}");
        rt.click_by_role_in("systems-panel", "button", "Layers");
        rt.settle_all();
        rt.frame(0.);
        let expanded = rect(&rt, "systems-panel");
        assert!(expanded[3] > panel[3] || panel[3] == height - 96.);
        assert_eq!(expanded[1] + expanded[3], height - 20.);
        assert!(rect(&rt, "system-browser")[3] > expanded[3]);
        rt.click_by_role_in("systems-panel", "button", "Layers");
        rt.settle_all();
        rt.frame(0.);
        assert_eq!(rect(&rt, "systems-panel"), panel);
    }
}

#[test]
fn closing_credits_does_not_move_hint() {
    let mut rt = desktop::<1440>();
    let hint = rect(&rt, "scene-gesture-text");
    let tools = rect(&rt, "scene-tools-anchor");
    for action in [
        "Other",
        "Credits and licences",
        "Close panel",
        "Slice view",
        "3D view",
    ] {
        rt.click_by_role("button", action);
        for _ in 0..24 {
            rt.frame(1. / 60.);
            if rt.state.body.plane == 0 {
                assert_eq!(rect(&rt, "scene-gesture-text"), hint, "{action}");
            }
            assert_eq!(rect(&rt, "scene-tools-anchor"), tools, "{action}");
        }
    }
}
#[test]
fn scene_titles_reserve_space() {
    for mut rt in [
        desktop::<860>(),
        desktop::<1024>(),
        desktop::<1440>(),
        desktop::<1920>(),
    ] {
        for title in [
            "Cavernous sinus overview",
            "Brainstem and cranial nerves",
            "Liver, stomach, pancreas and vessels",
        ] {
            rt.update(|s, tx| {
                s.body.load_system(3);
                s.body.tree.scene = Some(title);
                tx.instant();
            });
            rt.frame(0.);
            let [x, _, w, _] = rect(&rt, "scene-name");
            let [tx, _, tw, _] = rect(&rt, "scene-toolbar");
            assert!(tx + tw <= rt.viewport().0 + 0.1);
            for label in ["Arteries", "Veins", "Nerves", "Add", "Compare"] {
                for e in rt.find_all_by_role_in("scene-toolbar", "button", label) {
                    assert!(e.rect[0] >= x + w + 4., "{title} / {label}: {:?}", e.rect);
                }
            }
        }
    }
}
#[test]
fn add_from_toolbar_preserves_scene_and_is_reversible() {
    let mut rt = desktop::<1440>();
    let original = rt.state.body.visible();
    let position=rect(&rt,"scene-add");
    rt.click_by_role("button", "Add");
    assert!(rt.state.body.adding);
    assert_eq!(rect(&rt,"scene-add"),position);
    for ch in "femur".chars() {
        rt.key(rune::KeyEvent {
            key: Key::Text(ch.to_string()),
            mods: Default::default(),
        });
        rt.frame(0.);
    }
    rt.click_by_role("button", "Add to scene · ligament of head of femur");
    assert!(rt.state.body.adding);
    assert_eq!(rt.state.body.visible().len(), original.len() + 2);
    rt.click_by_role("button", "Remove");
    assert_eq!(rt.state.body.visible(), original);
    rt.click_by_role("button", "Close");
    assert!(!rt.state.body.adding);
    assert_eq!(rect(&rt,"scene-add"),position);
    rt.click_by_role("button", "Compare");
    assert!(rt.state.body.compare_mode);
    assert!(rt.find_all_by_role("button", "Add").is_empty());
}
