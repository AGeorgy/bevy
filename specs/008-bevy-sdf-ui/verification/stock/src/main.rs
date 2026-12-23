//! Clean stock-only rendering of the shared comparison inputs.
use bevy::math::ops::sin;
use bevy::{
    prelude::*,
    ui::{AngularColorStop, ColorStop, RadialGradientShape},
};
#[allow(
    dead_code,
    reason = "This external adapter only accepts matched capture inputs."
)]
#[path = "../../../../../examples/shared/sdf_ui/args.rs"]
mod args;
#[path = "../../../../../examples/shared/sdf_ui/matched.rs"]
mod matched;
#[path = "../../../../../examples/shared/sdf_ui/offscreen.rs"]
mod offscreen;

fn color([r, g, b]: [f32; 3]) -> Color {
    Color::linear_rgb(r, g, b)
}
fn node(size: [f32; 2]) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: px(size[0]),
        height: px(size[1]),
        ..default()
    }
}
#[path = "../../../../../examples/shared/sdf_ui/trial.rs"]
mod trial;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let argv = std::env::args().skip(1).collect::<Vec<_>>();
    if let Some((flag, paths)) = argv.split_first()
        && flag == "--compare-v1"
    {
        return trial::compare_files(paths);
    }
    let request = args::Request::parse(&argv, false)?;
    if let args::Request::Bench(ref input) = request
        && let args::Case::Matched(id) = input.case
    {
        let stimulus = matched::stimulus(id, input.size, 0)?;
        return trial::run(
            input,
            "stock",
            stimulus.items.len(),
            |app, target, _| spawn(app, target, &stimulus),
            |_, _, _| Ok(()),
            |app, entities| {
                use bevy::render::{
                    render_phase::ViewSortedRenderPhases, render_resource::PipelineCache, RenderApp,
                };
                let world = app.sub_app(RenderApp).world();
                let cache = world.resource::<PipelineCache>();
                let count = world
                    .resource::<ViewSortedRenderPhases<bevy::ui_render::TransparentUi>>()
                    .0
                    .values()
                    .flat_map(|p| p.items.values())
                    .filter(|item| cache.get_render_pipeline(item.pipeline).is_some())
                    .map(|item| item.entity.1.id())
                    .filter(|id| entities.contains(id))
                    .collect::<std::collections::HashSet<_>>()
                    .len();
                trial::Observation {
                    count,
                    mode: None,
                    tiles: None,
                }
            },
            |_| serde_json::Value::Null,
        );
    }
    let args::Request::Capture {
        case: args::Case::Matched(id),
        size,
        frame,
    } = request
    else {
        return Err("Expected match-NN capture".into());
    };
    let mut stimulus = matched::stimulus(id, size, frame)?;
    let mask = std::env::var_os("SDF_COVERAGE").is_some();
    if mask {
        stimulus.coverage_only();
    }
    offscreen::capture(
        size,
        mask,
        false,
        |app, target| spawn(app, target, &stimulus).map(drop),
        |_| true,
    )
}
fn spawn(
    app: &mut App,
    target: bevy::camera::RenderTarget,
    stimulus: &matched::Stimulus,
) -> Result<std::collections::HashSet<Entity>, &'static str> {
    let mut entities = std::collections::HashSet::new();
    let world = app.world_mut();
    let camera = world.spawn((Camera2d, target, Msaa::Off)).id();
    let root = world
        .spawn((
            UiTargetCamera(camera),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .id();
    for item in &stimulus.items {
        let mut parent = root;
        let mut position = Vec2::from(item.center);
        for &clip in &item.clips {
            let offset = (position - Vec2::from(clip) * 0.5 + 0.5).floor();
            parent = world
                .spawn((
                    ChildOf(parent),
                    Node {
                        overflow: Overflow::clip(),
                        ..node(clip)
                    },
                    UiTransform::from_xy(px(offset.x), px(offset.y)),
                ))
                .id();
            position -= offset;
        }
        let offset = position - Vec2::from(item.size) * 0.5 + Vec2::from(item.delta);
        let mut entity = world.spawn((
            ChildOf(parent),
            Node {
                border: UiRect::all(px(item.border)),
                border_radius: BorderRadius::all(px(item.radius)),
                ..node(item.size)
            },
            UiTransform {
                translation: Val2::px(offset.x, offset.y),
                rotation: Rot2::radians(item.angle),
                scale: Vec2::splat(item.scale),
            },
        ));
        entities.insert(entity.id());
        let space = InterpolationColorSpace::LinearRgba;
        if item.ramp > 0 {
            let stops = || stimulus.palette.map(|c| ColorStop::auto(color(c))).to_vec();
            let g: Gradient = match item.ramp {
                1 => LinearGradient::to_right(stops())
                    .in_color_space(space)
                    .into(),
                2 => RadialGradient::new(
                    UiPosition::CENTER,
                    RadialGradientShape::Circle(px(item.radial_radius)),
                    stops(),
                )
                .in_color_space(space)
                .into(),
                _ => ConicGradient::new(
                    UiPosition::CENTER,
                    stimulus
                        .palette
                        .map(|c| AngularColorStop::auto(color(c)))
                        .to_vec(),
                )
                .in_color_space(space)
                .into(),
            };
            entity.insert(BackgroundGradient(vec![g]));
        } else if item.border > 0. {
            entity.insert(BorderColor::all(color(item.color)));
        } else {
            entity.insert(BackgroundColor(color(item.color)));
        }
        if item.shadow {
            entity.insert(BoxShadow::new(
                Color::linear_rgba(0., 0., 0., 0.3),
                px(2),
                px(3),
                px(0),
                px(3),
            ));
        }
    }
    Ok(entities)
}
