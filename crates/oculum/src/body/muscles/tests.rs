use super::*;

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
