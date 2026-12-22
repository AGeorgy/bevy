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
    assert_eq!(grid.copies().len(), 3);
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
            draft.apply(&mut world.commands().entity(tile), 0.);
            world.flush();
        }
    }
    let entity = world.entity(tile);
    assert!(entity.contains::<SdfMask>());
    assert!(entity.contains::<SdfEffects>());
    assert!(entity.contains::<SdfGradients>());
    assert!(entity.contains::<SdfLighting>());
    assert!(entity.contains::<SdfModifiers>());
}
