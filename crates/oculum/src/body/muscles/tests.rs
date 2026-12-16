use super::*;

#[test]
fn rendered_muscle_disclosures_and_motion_buttons() {
    let mut rt = rune::Runtime::new(
        AppState::new(),
        |s, _| col().w(242.).child(system_tree(&s.body)),
        (242., 2400.),
        rune::Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.click_by_role("button", "Muscles");
    rt.click_by_role_in("tree-level-2", "button", "Movements");
    for (i, name) in GROUPS.iter().enumerate() {
        rt.click_by_role_in("tree-level-3", "button", name);
        assert_eq!(MOTIONS[rt.state.body.muscle.motion.unwrap()].0, i);
    }
    rt.click_by_role_in("tree-level-2", "button", "Attachments");
    assert_eq!(rt.state.body.muscle.scene, Some("Attachments"));
    for (g, (title, scenes)) in REGIONAL.iter().enumerate() {
        rt.click_by_role_in("tree-level-2", "button", title);
        for (i, (name, _)) in scenes.iter().enumerate() {
            let depth = if let Some((first, group)) = disclosure(g, i) {
                if first == i {
                    rt.click_by_role_in("tree-level-3", "button", group);
                }
                4
            } else {
                3
            };
            rt.click_by_role_in(&format!("tree-level-{depth}"), "button", name);
            assert_eq!(rt.state.body.muscle.preset, Some((g, i)));
            for (v, option) in views(name).iter().enumerate() {
                rt.click_by_role_in(&format!("tree-level-{}", depth + 1), "button", option);
                assert_eq!(rt.state.body.muscle.view, v);
            }
        }
    }
}

#[test]
fn regional_views_resolve_against_the_packed_catalog() {
    let mut b = Body::new();
    b.load_system(1);
    for (g, (_, entries)) in REGIONAL.iter().enumerate() {
        for (i, (name, _)) in entries.iter().enumerate() {
            for v in 0..views(name).len().max(1) {
                regional(&mut b, g, i, v);
                assert_eq!(b.muscle.preset, Some((g, i)), "{name}");
                assert_eq!(b.muscle.view, v, "{name}");
                let parts: Vec<_> = b.visible().iter().map(|&id| &catalog().parts[id]).collect();
                assert!(parts.iter().any(|p| p.layer == 1), "{name}");
                if i != 0 && (g >= 3 || *name == "Eye") {
                    assert!(!parts.iter().any(|p| p.name.starts_with("Left ")), "{name}");
                }
                if *name == "Eye" {
                    assert_eq!(parts.iter().filter(|p| p.layer == 1).count(), 11);
                    assert!(parts.iter().any(|p| p.name == "Right optic nerve (II)"));
                    assert!(!b.orbit);
                }
                if *name == "Plantar aponeurosis" {
                    assert_eq!(
                        catalog().parts[b.selected.unwrap()].name,
                        "Right plantar aponeurosis"
                    );
                }
            }
        }
    }
}

#[test]
fn movements_resolve_their_prime_movers_without_accessory_sheaths() {
    let mut b = Body::new();
    b.load_system(1);
    for (i, (_, name, _, terms)) in MOTIONS.iter().enumerate() {
        movement(&mut b, i);
        let visible = b.visible();
        for term in terms.split('|') {
            assert!(
                visible.iter().any(|&id| {
                    let p = &catalog().parts[id];
                    p.layer == 1
                        && p.name.contains(term)
                        && p.name.starts_with("Right ")
                        && !matches(&p.name, "bursa|sheath|tendon of")
                }),
                "{name}: {term}"
            );
        }
    }
}
