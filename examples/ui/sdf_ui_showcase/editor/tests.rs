use super::*;
#[test]
fn vertex_edits_keep_the_path_radius_and_minimum_count() {
    let mut line = Draft::new(48);
    line.edit_geometry(6, 5.).unwrap();
    line.vertex(0, true).unwrap();
    assert_eq!(line.geometry.last(), Some(&5.));
    line.vertex(0, false).unwrap();
    line.vertex(0, false).unwrap();
    let previous = line.geometry.clone();
    assert!(line.vertex(0, false).is_err());
    assert_eq!(line.geometry, previous);
    let mut polygon = Draft::new(33);
    polygon.vertex(9, true).unwrap();
    polygon.edit_geometry(11, 14.).unwrap();
    assert_eq!(polygon.geometry.len(), 12);
}

#[test]
fn swapping_coats_keeps_independent_ramps_and_stop_lists() {
    let mut draft = Draft::new(1);
    draft.pages[4][1] = 0.7;
    draft.swap_coats();
    draft.pages[4][1] = 1.3;
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::Equal);
    draft.select_stop(&keys);
    draft.swap_coats();
    assert_eq!(draft.stop, 0);
    assert_eq!(draft.stops.len(), 2);
    let pair = draft.gradient().unwrap();
    assert_eq!(pair.fill.unwrap().ramp(), Ramp::Linear(0.7));
    assert_eq!(pair.stroke.unwrap().ramp(), Ramp::Linear(1.3));
    draft.swap_coats();
    assert_eq!(draft.stop, 1);
    assert_eq!(draft.stops.len(), 3);
}
#[test]
fn variable_perimeter_keeps_the_selected_cell_and_its_neighbors() {
    let mut draft = Draft::new(1);
    draft.pages[9][0] = 9.;
    draft.pages[9][1] = 10.;
    draft.pages[9][2] = 10.;
    draft.edited[19] = true;
    draft.pages[19] = vec![0., 2., 0., 0., 0.];
    draft.cells.insert((2, 0), [0., 0., 14., 0., 0.]);
    let (_, copies) = draft.modifiers().unwrap();
    let grid = copies.unwrap().0;
    assert_eq!(grid.count(), Some(3));
    assert!(grid.copies().is_none());
    let d = grid
        .distance(&Shape::circle(1.).unwrap(), Vec2::new(4., 0.))
        .unwrap();
    assert!((d - 2.).abs() < 1e-5);
}
#[test]
fn every_page_has_reachable_edits_and_rebuilds() {
    let mut world = World::new();
    let tile = world.spawn_empty().id();
    for (page, fields) in PAGES.iter().enumerate().skip(1) {
        let _icon = badge(page);
        assert!(fields.len() <= 10);
        for (field, &(initial, step)) in fields.iter().enumerate() {
            let mut draft = Draft::new(1);
            draft.edited[page] = true;
            draft.validate(page).unwrap();
            for endpoint in draft.limits(page, field) {
                draft.pages[page][field] = endpoint;
                draft
                    .validate(page)
                    .unwrap_or_else(|e| panic!("Page {page}, field {field}, {endpoint}: {e}"));
            }
            draft.pages[page][field] = initial + step;
            if draft.validate(page).is_err() {
                draft.pages[page][field] = initial - step;
            }
            draft
                .validate(page)
                .unwrap_or_else(|e| panic!("Page {page}, field {field}: {e}"));
            if page == 23 {
                // Arm the optional components before testing removal and restoration.
                for (p, i, v) in [(10, 0, 0.5), (11, 5, 4.), (15, 3, 1.)] {
                    draft.set(p, i, v).unwrap();
                }
            }
            draft.apply(&mut world.commands().entity(tile), 0.);
            world.flush();
            if page == 23 {
                let e = world.entity(tile);
                assert_eq!(e.contains::<SdfLighting>(), field != 7);
                assert_eq!(e.contains::<SdfOcclusion>(), field != 8);
                assert_eq!(e.contains::<SdfMask>(), field != 9);
                draft.set(page, field, 1.).unwrap();
                draft.apply(&mut world.commands().entity(tile), 0.);
                world.flush();
            }
        }
    }
    let entity = world.entity(tile);
    assert!(entity.contains::<SdfMask>());
    assert!(entity.contains::<SdfEffects>());
    assert!(entity.contains::<SdfGradients>());
    assert!(entity.contains::<SdfLighting>());
    assert!(entity.contains::<SdfModifiers>());
}

#[test]
fn saved_sources_can_be_revisited_without_changing_their_neighbors() {
    let mut draft = Draft::new(1);
    for page in [10, 11, 18] {
        let field = match page {
            10 => 2,
            11 => 3,
            _ => 2,
        };
        let original = draft.pages[page][field];
        draft.select_source(page, KeyCode::Equal);
        draft.pages[page][field] = 0.75;
        draft.select_source(page, KeyCode::PageUp);
        assert_eq!(draft.pages[page][field], original);
        draft.pages[page][field] = 0.25;
        draft.select_source(page, KeyCode::PageDown);
        assert_eq!(draft.pages[page][field], 0.75);
        draft.select_source(page, KeyCode::PageUp);
        assert_eq!(draft.pages[page][field], 0.25);
        draft.select_source(page, KeyCode::Minus);
        assert_eq!(draft.pages[page][field], 0.75);
    }
}

#[test]
fn rejected_controls_keep_the_previous_material() {
    let mut draft = Draft::new(1);
    draft.set(4, 0, 2.).unwrap();
    draft.set(4, 4, 5.).unwrap();
    let before = draft.gradient().unwrap().fill.unwrap().ramp();
    assert!(draft.set(4, 5, 0.).is_err());
    assert_eq!(draft.gradient().unwrap().fill.unwrap().ramp(), before);
    assert!(draft.set(1, 0, f32::NAN).is_err());
    assert!(draft.set(2, 0, -0.01).is_err());
    assert!(!draft.edited[2]);
}

#[test]
fn ordering_visits_every_range_and_domain_permutation() {
    use std::collections::BTreeSet;
    assert_eq!(
        (0..6)
            .map(material::permutation::<3>)
            .collect::<BTreeSet<_>>()
            .len(),
        6
    );
    assert_eq!(
        (0..24)
            .map(material::permutation::<4>)
            .collect::<BTreeSet<_>>()
            .len(),
        24
    );
}

#[test]
fn disabling_and_reenabling_each_effect_preserves_its_settings() {
    let mut draft = Draft::new(1);
    for (page, index, value) in [
        (12, 1, 1.),
        (12, 3, 1.),
        (12, 4, 3.),
        (12, 8, 1.),
        (13, 2, 24.),
        (14, 4, 3.),
    ] {
        draft.set(page, index, value).unwrap();
    }
    for i in 0..7 {
        draft.set(23, i, 0.).unwrap();
        let effects = draft.effects().unwrap();
        let active = [
            effects.glow.is_some(),
            effects.bloom.is_some(),
            effects.blur.get() > 0.,
            effects.shadow.is_some(),
            effects.lens.is_some(),
            effects.grid.is_some(),
            effects.fog.is_some(),
        ];
        assert!(!active[i]);
        assert_eq!(active.iter().filter(|&&on| on).count(), 6);
        draft.set(23, i, 1.).unwrap();
    }
    assert_eq!(draft.effects().unwrap().blur.get(), 3.);
}

#[test]
fn compact_domains_accept_only_valid_sparse_edits() {
    for mode in [7., 10., 11., 12.] {
        let mut draft = Draft::new(1);
        draft.set(9, 0, mode).unwrap();
        draft.set(9, 7, 1.).unwrap();
        draft.set(20, 0, 1.).unwrap();
        draft.set(20, 2, 4.).unwrap();
        draft.set(20, 4, 0.5).unwrap();
        let (_, copies) = draft.modifiers().unwrap();
        let repeat = copies.unwrap().0;
        assert!(repeat.copies().is_none());
        assert_eq!(repeat.replacements().len(), 1);
        assert_eq!(repeat.at([1, 0]).unwrap().parameters().1, 0.5);
        assert_eq!(repeat.at([0, 0]).unwrap().parameters().1, 1.);
        if mode == 12. {
            assert!(repeat.at([-1, 0]).is_none());
        }
    }
    let mut plane = Draft::new(49);
    assert!(plane.set(9, 0, 10.).is_err());
    assert_eq!(plane.pages[9][0], 0.);
    plane.set(9, 0, 1.).unwrap();
    assert!(plane.modifiers().unwrap().1.is_none());
}
