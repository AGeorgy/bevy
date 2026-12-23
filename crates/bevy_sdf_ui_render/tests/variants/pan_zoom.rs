use bevy_sdf_ui_render::diagnostics::Experiment;

#[test]
fn shift_resample_and_world_start_cold() {
    for selector in ["o12-shift", "o12-resample", "o12-world"] {
        let trial = Experiment::select(selector).unwrap();
        assert_eq!(trial.requested(), selector);
        assert!(!trial.engaged());
        assert_ne!(trial.actual(), selector);
    }
}

#[path = "../../src/variants/pan_zoom.rs"]
mod motion;
use bevy_math::{UVec2, Vec2};
use motion::{plan, Disc, Frame, Policy};

const SIZE: UVec2 = UVec2::new(171, 133);
fn frame(x: f32, y: f32, scale: f32) -> Frame {
    Frame {
        scale,
        discs: vec![Disc {
            entity: bevy_ecs::entity::Entity::PLACEHOLDER,
            center: Vec2::new(x, y),
            radius: 21.,
            opacity: 1.,
            fill: None,
        }],
    }
}
#[test]
fn signed_shifts_cover_each_exposed_pixel_once() {
    let source = frame(43., 80., 1.);
    for (dx, dy) in [(0, 0), (9, -5), (-40, 11), (-171, 3), (200, -300)] {
        let now = frame(43. + dx as f32, 80. + dy as f32, 1.);
        let p = plan(SIZE, Policy::Shift, &now, Some(&source), None, false);
        for y in 0..SIZE.y as i32 {
            for x in 0..SIZE.x as i32 {
                let inside = (0..SIZE.x as i32).contains(&(x - dx))
                    && (0..SIZE.y as i32).contains(&(y - dy));
                let painted = p
                    .regions
                    .iter()
                    .filter(|r| {
                        (UVec2::new(x as u32, y as u32).cmpge(r.min)
                            & UVec2::new(x as u32, y as u32).cmplt(r.max))
                        .all()
                    })
                    .count();
                assert_eq!(painted, usize::from(!inside));
            }
        }
        assert_eq!(p.counts[0] + p.counts[1], (SIZE.x * SIZE.y) as usize);
    }
}

#[test]
fn reprojected_edges_and_settled_frames_use_exact_fields() {
    let old = frame(50., 50., 1.);
    for now in [frame(50.5, 50., 1.), frame(100., 100., 2.)] {
        let p = plan(SIZE, Policy::Resample, &now, Some(&old), None, false);
        assert!(p.counts[3] > 0);
        assert!(p
            .regions
            .iter()
            .any(|r| r.contains((now.discs[0].center + Vec2::X * 21. * now.scale).as_uvec2())));
        let settled = plan(SIZE, Policy::Resample, &now, Some(&now), None, true);
        assert_eq!(settled.counts[4], (SIZE.x * SIZE.y) as usize);
        assert_eq!(
            plan(SIZE, Policy::Shift, &now, Some(&old), None, false).counts[0],
            0
        );
    }
}

#[test]
fn returning_to_world_level_requires_matching_content() {
    let old = frame(50., 50., 1.);
    let zoom = frame(100., 100., 2.);
    let mut now = frame(57., 50., 1.);
    let p = plan(SIZE, Policy::World, &now, Some(&zoom), Some(&old), false);
    assert!(p.other);
    assert_eq!(p.counts[5], (SIZE.x - 7) as usize * SIZE.y as usize);
    assert_eq!(p.mapping.unwrap().x, -7.);
    now.discs[0].radius = 20.;
    assert_eq!(
        plan(SIZE, Policy::World, &now, Some(&zoom), Some(&old), false).counts[0],
        0
    );
    assert_eq!(
        plan(SIZE, Policy::World, &now, None, None, false).counts[0],
        0
    );
}

#[test]
fn temporary_frames_cannot_seed_shifts_or_enter_the_world_cache() {
    let a = frame(50., 50., 1.);
    let b = frame(50.5, 50., 1.);
    let c = frame(51.5, 50., 1.);
    let z = frame(100., 100., 2.);
    let temporary = plan(SIZE, Policy::World, &b, Some(&a), None, false).counts[3] > 0;
    assert!(temporary);
    for next in [&c, &z] {
        let old = b.retain_for(next, temporary).then_some(&b);
        assert!(old.is_none());
        let next_plan = plan(SIZE, Policy::World, next, old, None, false);
        assert_eq!(next_plan.counts[1], (SIZE.x * SIZE.y) as usize);
        let back = plan(SIZE, Policy::World, &b, Some(next), old, false);
        assert_eq!(back.counts[5], 0);
    }
    assert!(b.retain_for(&b, temporary));
    assert_eq!(
        plan(SIZE, Policy::World, &c, Some(&c), None, false).counts[0],
        (SIZE.x * SIZE.y) as usize
    );
}
