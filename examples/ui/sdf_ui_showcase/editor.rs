//! Per-tile editing. Drafts are converted through the public constructors
//! before replacing the entity or the previous set of control values.
use super::{booleans::Page, catalogue, centered, expanded::Swatch, paint};
use bevy::{
    prelude::*,
    sdf::{
        modifiers::{CopyTransform, Modifier, Repetition},
        Shape,
    },
    sdf_ui::*,
    ui::InterpolationColorSpace as Space,
};

#[derive(Component)]
pub(super) struct Handle(usize);
#[derive(Component)]
pub(super) struct Panel;
#[derive(Component)]
pub(super) struct Indicator(usize);
#[derive(Component)]
pub(super) struct Target(pub usize);

#[derive(Resource, Default)]
pub(super) struct Editor {
    selected: usize,
    page: usize,
    field: usize,
    drag: Option<(f32, f32)>,
    pub(super) captured: bool,
    rejected: bool,
    pub(super) shortcut: Option<KeyCode>,
}

#[derive(Component)]
pub(crate) struct Draft {
    geometry: Vec<f32>,
    model: usize,
    bounds: Option<Entity>,
    stops: Vec<Vec<f32>>,
    stop: usize,
    other_ramp: Option<SdfGradient>,
    other_controls: Option<RampControls>,
    texels: std::collections::BTreeMap<(usize, usize), SdfFill>,
    sources: sources::Sources,
    order: [usize; 2],
    cells: std::collections::BTreeMap<(i32, i32), [f32; 5]>,
    pages: Vec<Vec<f32>>,
    edited: [bool; PAGES.len()],
}

struct RampControls {
    pages: Vec<Vec<f32>>,
    stops: Vec<Vec<f32>>,
    selected: usize,
}

#[path = "editor/pages.rs"]
mod pages;
#[path = "editor/sources.rs"]
mod sources;
use pages::PAGES;
#[path = "editor/material.rs"]
mod material;

fn channel(v: f32) -> Result<f32, &'static str> {
    if (0.0..=1.0).contains(&v) {
        Ok(v)
    } else {
        Err("Expected a unit channel")
    }
}
fn color(v: &[f32]) -> Result<SdfFill, &'static str> {
    SdfFill::solid(LinearRgba::new(
        channel(v[0])?,
        channel(v[1])?,
        channel(v[2])?,
        channel(v[3])?,
    ))
}
fn choice(v: f32, max: usize) -> Result<usize, &'static str> {
    if v.fract() != 0. || v < 0. || v > max as f32 {
        Err("Outside the selector")
    } else {
        Ok(v as usize)
    }
}

impl Draft {
    pub(crate) fn new(id: usize) -> Self {
        let mut pages: Vec<Vec<f32>> = PAGES
            .iter()
            .map(|p| p.iter().map(|v| v.0).collect())
            .collect();
        if matches!(id, 6 | 35 | 37 | 42 | 44 | 46 | 48 | 52) {
            pages[3][0] = 7.;
        }
        let first = pages[5].clone();
        let mut last = first.clone();
        last[0..3].fill(1.);
        last[4] = 1.;
        Self {
            stops: vec![first, last],
            stop: 0,
            other_ramp: None,
            other_controls: None,
            cells: default(),
            texels: default(),
            sources: default(),
            order: [0; 2],
            model: id,
            bounds: None,
            geometry: catalogue::row(id).unwrap().values(),
            pages,
            edited: [false; PAGES.len()],
        }
    }
    fn path(&self, values: &[f32]) -> Result<Shape, &'static str> {
        let (points, tail) = values.as_chunks::<2>();
        match (self.model, tail) {
            (33, []) => Shape::polygon(points),
            (48, [r]) => Shape::polyline(points, *r),
            _ => Err("Expected a complete vertex list"),
        }
    }

    fn check_repeat_support(&self, shape: &Shape) -> Result<(), &'static str> {
        if self.pages[9][0] >= 10. && Repetition::support(shape).is_none() {
            return Err("Unlimited repetition requires bounded geometry");
        }
        Ok(())
    }

    fn edit_geometry(&mut self, i: usize, value: f32) -> Result<Shape, &'static str> {
        let mut values = self.geometry.clone();
        let shape = if matches!(self.model, 33 | 48) {
            values[i] = value;
            self.path(&values)?
        } else {
            catalogue::row(self.model)?.edit(&mut values, i, value)?
        };
        self.check_repeat_support(&shape)?;
        self.geometry = values;
        Ok(shape)
    }

    fn vertex(&mut self, field: usize, insert: bool) -> Result<Shape, &'static str> {
        let mut values = self.geometry.clone();
        let count = values.len() / 2;
        let index = (field / 2).min(count - 1);
        if insert {
            let next = if index + 1 < count {
                index + 1
            } else if self.model == 33 {
                0
            } else {
                index
            };
            let mid =
                [0, 1].map(|axis| 0.5 * values[2 * index + axis] + 0.5 * values[2 * next + axis]);
            let at = 2 * (index + 1);
            values.splice(at..at, mid);
        } else {
            values.drain(2 * index..2 * index + 2);
        }
        let result = self.path(&values)?;
        self.check_repeat_support(&result)?;
        self.geometry = values;
        Ok(result)
    }

    pub(crate) const PAGE_COUNT: usize = PAGES.len();

    pub(crate) fn placement(&self, scale: f32) -> (UiTransform, SdfAntialias) {
        let v = &self.pages[1];
        (
            UiTransform {
                translation: Val2::px(v[0], v[1]),
                scale: Vec2::new(v[2], v[3]) * scale,
                rotation: Rot2::radians(v[4]),
            },
            SdfAntialias(v[5].try_into().unwrap()),
        )
    }

    /// The live controls and the readback fixture share this atomic edit.
    pub(crate) fn set(&mut self, page: usize, i: usize, value: f32) -> Result<(), &'static str> {
        if !value.is_finite() {
            return Err("Expected a finite control value");
        }
        let current = *self
            .pages
            .get(page)
            .and_then(|v| v.get(i))
            .ok_or("Unknown control")?;
        if page == 4 && i == 8 {
            choice(value, 1)?;
            if value != current {
                self.swap_coats();
            }
            return Ok(());
        }
        let previous = self.edited[page];
        self.edited[page] = true;
        self.pages[page][i] = value;
        if let Err(error) = self.validate(page) {
            self.pages[page][i] = current;
            self.edited[page] = previous;
            return Err(error);
        }
        if page == 15 && i >= 4 {
            self.texels.remove(&(0, 0));
            if self.pages[22][2..4] == [0., 0.] {
                let channels: [f32; 4] = self.pages[15][4..].try_into().unwrap();
                self.pages[22][4..].copy_from_slice(&channels);
            }
        } else if page == 22 {
            let v = &self.pages[22];
            let key = (v[2] as usize, v[3] as usize);
            if i == 2 || i == 3 {
                let fallback = if key == (0, 0) {
                    color(&self.pages[15][4..]).unwrap()
                } else {
                    SdfFill::default()
                };
                let c = self.texels.get(&key).copied().unwrap_or(fallback).color();
                self.pages[22][4..].copy_from_slice(&[c.red, c.green, c.blue, c.alpha]);
            } else if i >= 4 {
                let paint = color(&v[4..]).unwrap();
                self.texels.insert(key, paint);
                if key == (0, 0) {
                    let channels: [f32; 4] = self.pages[22][4..].try_into().unwrap();
                    self.pages[15][4..].copy_from_slice(&channels);
                }
            }
        } else if page == 20 {
            let v = &self.pages[20];
            let key = (v[0] as i32, v[1] as i32);
            if i < 2 {
                let controls = self
                    .cells
                    .get(&key)
                    .copied()
                    .unwrap_or([0., 0., 1., 0., 0.]);
                self.pages[20][2..].copy_from_slice(&controls);
            } else {
                let controls = v[2..].try_into().unwrap();
                if controls == [0., 0., 1., 0., 0.] {
                    self.cells.remove(&key);
                } else {
                    self.cells.insert(key, controls);
                }
            }
        }
        Ok(())
    }

    fn validate(&self, page: usize) -> Result<(), &'static str> {
        match page {
            1 => {
                bevy::sdf::ScreenPixels::try_from(self.pages[1][5])?;
            }
            2 | 3 => {
                color(&self.pages[2])?;
                self.stroke()?;
            }
            4..=6 => {
                self.gradient()?;
            }
            7..=9 | 19 | 20 => {
                self.modifiers()?;
            }
            10 | 11 | 18 | 21 => {
                self.lights(0.)?;
            }
            12..=14 | 16 | 17 => {
                self.effects()?;
            }
            23 => {
                for &value in &self.pages[23] {
                    choice(value, 1)?;
                }
            }
            _ => {
                self.mask()?;
            }
        }
        Ok(())
    }
    pub(crate) fn apply(&self, entity: &mut EntityCommands, seconds: f32) {
        if self.model == 46 && self.edited[21] {
            let mut values = self.geometry.clone();
            values[6] += seconds * self.pages[21][5];
            if let Ok(path) = catalogue::row(46).unwrap().build(&values) {
                entity.insert(SdfShape(path));
            }
        }
        if self.edited[2] {
            entity.insert(color(&self.pages[2]).unwrap());
            if !self.edited[4..=6].contains(&true) {
                entity.remove::<SdfGradients>();
            }
        }
        if self.edited[2] || self.edited[3] {
            entity.insert(self.stroke().unwrap());
        }
        if self.edited[4..=6].contains(&true) {
            entity.insert(self.gradient().unwrap());
        }
        if self.edited[7..=9].contains(&true) || self.edited[19] || self.edited[20] {
            let (mods, copies) = self.modifiers().unwrap();
            entity.insert(mods);
            if let Some(copies) = copies {
                entity.insert(copies);
            } else {
                entity.remove::<SdfCopies>();
            }
        }
        if self.edited[10] || self.edited[11] || self.edited[18] || self.pages[21][0] == 1. {
            entity.insert(self.lights(seconds).unwrap());
        }
        if self.edited[12..=14].contains(&true) || self.edited[16] || self.edited[17] {
            entity.insert(self.effects().unwrap());
        } else if self.edited[23] {
            let enabled = self.switches();
            entity
                .entry::<SdfEffects>()
                .and_modify(move |mut fx| Self::filter_effects(&mut fx, enabled));
        }
        if self.edited[15] || self.edited[22] {
            entity.insert(self.mask().unwrap());
        }
        let flags = self.switches();
        if !flags[7] {
            entity.remove::<SdfLighting>();
        }
        if !flags[8] {
            entity.remove::<SdfOcclusion>();
        }
        if !flags[9] {
            entity.remove::<SdfMask>();
        }
    }
}

// The badge identifies the active page without requiring a text renderer.
fn badge(page: usize) -> Shape {
    use core::f32::consts::TAU;
    match page {
        0 => Shape::triangle([[-11., 9.], [0., -11.], [11., 9.]]),
        1 => Shape::cross(22., 6., 0.),
        2 => Shape::circle(10.),
        3 => Shape::ring(11., 3., 0., TAU),
        4 => Shape::pie(11., 0., TAU * 0.75),
        5 => Shape::dashed([-12., 0.], [12., 0.], 1., 9., 0., 3.),
        6 => Shape::capsule([-8., 6.], [8., -6.], 3.),
        7 => Shape::arc(9., 3., 0., 4.7),
        8 => Shape::quadratic([-11., 6.], [0., -20.], [11., 6.], 2.),
        9 => Shape::stairs(4, 5., 5.),
        10 => Shape::star(8, 12., 7.),
        11 => Shape::moon(11., 10., [6., -3.]),
        12 => Shape::star(4, 12., 4.),
        13 => Shape::vesica(24., 14.),
        14 => Shape::rounded_x(14., 2.),
        15 => Shape::chamfer_box(19., 19., 5.),
        16 => Shape::heart(19.),
        17 => Shape::rhombus(22., 16.),
        18 => Shape::star(6, 12., 6.),
        19 => Shape::rectangle(20., 14.),
        20 => Shape::trapezoid(10., 22., 18.),
        23 => Shape::arc(9., 3., -1., 5.),
        22 => Shape::rounded_box(18., 18., [5.; 4]),
        _ => Shape::triangle([[-8., -10.], [10., 0.], [-8., 10.]]),
    }
    .unwrap()
}

const SHORTCUTS: [KeyCode; 10] = [
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::Home,
    KeyCode::End,
    KeyCode::Minus,
    KeyCode::Equal,
    KeyCode::PageDown,
    KeyCode::PageUp,
    KeyCode::KeyD,
    KeyCode::KeyM,
];
pub(super) fn spawn(commands: &mut Commands, root: Entity) {
    // Keep contextual actions in screen space above the panning surface.
    let toolbar = commands
        .spawn((
            Panel,
            ChildOf(root),
            Visibility::Hidden,
            ZIndex(20),
            Node {
                position_type: PositionType::Absolute,
                left: px(8.),
                top: px(6.),
                width: percent(68.),
                max_width: px(480.),
                height: px(40.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                ..default()
            },
        ))
        .id();
    for (index, key) in SHORTCUTS.into_iter().enumerate() {
        use KeyCode::*;
        let glyph = match key {
            ArrowLeft => Shape::triangle([[6., -8.], [-6., 0.], [6., 8.]]),
            ArrowRight => Shape::triangle([[-6., -8.], [6., 0.], [-6., 8.]]),
            Home => Shape::circle(3.),
            End => Shape::circle(9.),
            Minus => Shape::rectangle(16., 3.),
            Equal => Shape::cross(16., 3., 0.),
            PageUp => Shape::triangle([[-8., 6.], [0., -6.], [8., 6.]]),
            PageDown => Shape::triangle([[-8., -6.], [0., 6.], [8., -6.]]),
            KeyD => Shape::ring(10., 3., 0., core::f32::consts::TAU),
            _ => Shape::stairs(4, 4., 4.),
        };
        commands.spawn((
            ChildOf(toolbar),
            Handle(15 + index),
            Node {
                width: percent(10.),
                height: px(40.),
                ..default()
            },
            SdfShape(glyph.unwrap()),
            paint(0x61ffdc),
        ));
    }

    let panel = commands
        .spawn((
            Panel,
            ChildOf(root),
            Visibility::Hidden,
            ZIndex(20),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(4),
                width: percent(96),
                max_width: px(780),
                height: px(44),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                ..default()
            },
            SdfShape(Shape::rounded_box(780., 44., [12.; 4]).unwrap()),
            paint(0x0b1629),
        ))
        .id();
    for i in 0..15 {
        let glyph = match i {
            10 => Shape::triangle([[8., -10.], [-8., 0.], [8., 10.]]),
            11 => Shape::triangle([[-8., -10.], [8., 0.], [-8., 10.]]),
            12 => Shape::arc(9., 3., -1., 5.),
            13 => Shape::rounded_x(14., 2.),
            14 => Ok(badge(0)),
            _ => Shape::rounded_box(22., 22., [6.; 4]),
        };
        let handle = commands
            .spawn((
                Handle(i),
                ChildOf(panel),
                Node {
                    width: percent(6.5),
                    height: px(40),
                    ..centered(36., 40.)
                },
                SdfShape(glyph.unwrap()),
                paint(0xbde5f8),
            ))
            .id();
        if i < 10 {
            commands.spawn((
                ChildOf(handle),
                Indicator(i),
                centered(8., 8.),
                SdfShape(Shape::circle(3.).unwrap()),
                paint(0x091426),
            ));
        }
    }
}

pub(super) fn edit(
    mut commands: Commands,
    page: Res<Page>,
    mut state: ResMut<Editor>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Single<&Window>,
    tiles: Query<(Entity, &Target, &ComputedNode, &UiGlobalTransform)>,
    mut handles: Query<
        (
            Entity,
            &Handle,
            &ComputedNode,
            &UiGlobalTransform,
            &mut Visibility,
            &mut SdfFill,
        ),
        Without<Panel>,
    >,
    mut panels: Query<&mut Visibility, With<Panel>>,
    mut indicators: Query<(&Indicator, &mut UiTransform), Without<Swatch>>,
    mut shapes: Query<(Entity, &Swatch, &mut Draft, &mut SdfShape, &mut UiTransform)>,
) {
    state.captured = false;
    state.shortcut = None;
    if !page.expanded {
        for mut panel in &mut panels {
            *panel = Visibility::Hidden;
        }
        state.drag = None;
        return;
    }
    let mut fingers = touches.iter();
    let finger = fingers.next();
    let pressed = finger.map_or_else(
        || mouse.just_pressed(MouseButton::Left),
        |t| touches.just_pressed(t.id()),
    );
    let cursor = finger
        .map(|t| t.position())
        .or_else(|| window.cursor_position());
    let pinch = fingers.next().is_some();
    if pinch || (finger.is_none() && !mouse.pressed(MouseButton::Left)) {
        state.drag = None;
    }
    let mut action = None;
    let mut begin = false;
    if pressed
        && !pinch
        && let Some(p) = cursor
    {
        let pixel = p * window.scale_factor();
        if state.selected != 0 {
            action = handles
                .iter()
                .find(|(_, _, n, t, v, _)| {
                    **v != Visibility::Hidden && n.contains_point(**t, pixel)
                })
                .map(|(_, h, ..)| h.0);
        }
        if action.is_none()
            && let Some((_, tile, ..)) = tiles
                .iter()
                .find(|(_, _, n, t)| n.contains_point(**t, pixel))
        {
            if state.selected != tile.0 {
                state.field = 0;
                state.page = 0;
            }
            state.selected = tile.0;
            begin = true;
        }
    }
    state.shortcut = action
        .and_then(|i| i.checked_sub(15))
        .and_then(|i| SHORTCUTS.get(i))
        .copied();
    // Route touch and pointer controls locally without injecting app-wide keys.
    let mut local;
    let keys = if let Some(key) = state.shortcut {
        local = (*keys).clone();
        local.press(key);
        &local
    } else {
        &*keys
    };
    if keys.just_pressed(KeyCode::Tab) {
        state.selected = state.selected % catalogue::COUNT + 1;
        state.field = 0;
        state.drag = None;
    }
    if keys.just_pressed(KeyCode::Escape) || action == Some(13) {
        state.selected = 0;
        state.drag = None;
    }
    for mut panel in &mut panels {
        *panel = if state.selected == 0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    for (entity, target, ..) in &tiles {
        commands
            .entity(entity)
            .insert(paint(if target.0 == state.selected {
                0x225d72
            } else {
                0x142137
            }));
    }
    let Some((entity, swatch, mut draft, mut shape, mut transform)) =
        shapes.iter_mut().find(|(_, s, ..)| s.0 == state.selected)
    else {
        return;
    };
    let id = swatch.0;
    let next = keys.just_pressed(KeyCode::BracketRight) || action == Some(11);
    let prev = keys.just_pressed(KeyCode::BracketLeft) || action == Some(10);
    if next || prev {
        state.page =
            (state.page + if next { 1 } else { Draft::PAGE_COUNT - 1 }) % Draft::PAGE_COUNT;
        state.field = 0;
        state.drag = None;
        state.rejected = false;
    }
    let alternate = keys.just_pressed(KeyCode::KeyX) || (action == Some(14) && state.page == 0);
    if keys.just_pressed(KeyCode::KeyR) || action == Some(12) || alternate {
        let model = if !alternate || draft.model == catalogue::COUNT + catalogue::EXTRA {
            id
        } else {
            draft.model.max(catalogue::COUNT) + 1
        };
        if let Some(bounds) = draft.bounds.take() {
            commands.entity(bounds).despawn();
        }
        *draft = Draft::new(model);
        shape.0 = catalogue::example(model).unwrap();
        state.page = 0;
        state.field = 0;
        *transform = UiTransform::from_scale(Vec2::splat(if id == 43 { 0.36 } else { 0.6 }));
        let mut item = commands.entity(entity);
        item.remove::<(SdfMask, SdfStroke, SdfAntialias, LightMode)>()
            .insert(paint(super::COLORS[(id - 1) % 5]));
        if shape.0.is_open() || model == 43 {
            item.insert(SdfStroke {
                paint: paint(if model == 43 {
                    0x142137
                } else {
                    super::COLORS[(id - 1) % 5]
                }),
                width: StrokeWidth::Scaled(7_f32.try_into().unwrap()),
                ..default()
            });
        }
        state.drag = None;
        state.rejected = false;
    }
    let page = state.page;
    if page == 5 {
        draft.select_stop(keys);
    }
    if let Some(key) = [
        KeyCode::Equal,
        KeyCode::Minus,
        KeyCode::PageUp,
        KeyCode::PageDown,
    ]
    .into_iter()
    .find(|k| keys.just_pressed(*k))
    {
        draft.select_source(page, key);
        if matches!(page, 7 | 8) && matches!(key, KeyCode::PageUp | KeyCode::PageDown) {
            let count = if page == 7 { 6 } else { 24 };
            let delta = if key == KeyCode::PageUp { 1 } else { count - 1 };
            draft.order[page - 7] = (draft.order[page - 7] + delta) % count;
            draft.edited[page] = true;
        }
    }
    if page == 0
        && matches!(draft.model, 33 | 48)
        && (keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::Minus))
    {
        let add = keys.just_pressed(KeyCode::Equal);
        if let Ok(updated) = draft.vertex(state.field, add) {
            state.field = (state.field + if add { 2 } else { 0 }).min(draft.geometry.len() - 1);
            shape.0 = updated;
            state.rejected = false;
        } else {
            state.rejected = true;
        }
        state.drag = None;
    }
    let count = draft.values(page).len();
    if let Some(i) = action.filter(|&i| i < count.min(10)) {
        state.field = ((state.field / 10) * 10 + i).min(count - 1);
        begin = true;
    }
    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::ArrowRight) {
        state.drag = None;
        state.rejected = false;
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        state.field = (state.field + count - 1) % count;
    }
    if keys.just_pressed(KeyCode::ArrowRight) {
        state.field = (state.field + 1) % count;
    }
    let i = state.field;
    let current = draft.values(page)[i];
    let speed = if keys.pressed(KeyCode::ShiftLeft) {
        10.
    } else if keys.pressed(KeyCode::AltLeft) {
        0.1
    } else {
        1.
    };
    let step = draft.step(page, i) * speed;
    if begin && let Some(p) = cursor {
        state.drag = Some((p.x, current));
    }
    state.captured = state.drag.is_some() || action.is_some();
    let increment = i32::from(keys.just_pressed(KeyCode::ArrowUp))
        - i32::from(keys.just_pressed(KeyCode::ArrowDown));
    let mut value = current + increment as f32 * step;
    if let (Some((x, original)), Some(p)) = (state.drag, cursor) {
        value = original + ((p.x - x) / 4.).round() * step;
    }
    if keys.just_pressed(KeyCode::Home) || keys.just_pressed(KeyCode::End) {
        value = draft.limits(page, i)[usize::from(keys.just_pressed(KeyCode::End))];
    }
    if keys.just_pressed(KeyCode::Digit0) {
        value = 0.;
    }
    if value != current && value.is_finite() {
        if page == 0 {
            match draft.edit_geometry(i, value) {
                Ok(updated) => {
                    shape.0 = updated;
                    state.rejected = false;
                }
                Err(_) => state.rejected = true,
            }
        } else {
            state.rejected = draft.set(page, i, value).is_err();
            if !state.rejected && page == 1 {
                let (placement, aa) = draft.placement(if id == 43 { 0.36 } else { 0.6 });
                *transform = placement;
                commands.entity(entity).insert(aa);
            }
        }
    }
    if draft.model == 52 && (draft.bounds.is_none() || shape.is_changed()) {
        // Keep exact extrema independent of the visible polyline's tolerance.
        let points = draft.geometry.as_chunks::<2>().0.try_into().unwrap();
        if let Some(rect) = bevy::sdf::cubic_bounds(points) {
            let bounds = *draft.bounds.get_or_insert_with(|| {
                commands
                    .spawn((
                        ChildOf(entity),
                        centered(1., 1.),
                        SdfFill::NONE,
                        SdfStroke {
                            paint: paint(0x61ffdc),
                            width: StrokeWidth::Fixed(2_f32.try_into().unwrap()),
                            ..default()
                        },
                    ))
                    .id()
            });
            let center = rect.center();
            commands.entity(bounds).insert((
                UiTransform::from_xy(px(center.x), px(center.y)),
                SdfShape(Shape::rectangle(rect.width(), rect.height()).unwrap()),
            ));
        }
    }
    for (button, handle, _, _, mut visible, mut fill) in &mut handles {
        if handle.0 == 14 {
            commands.entity(button).insert(SdfShape(badge(page)));
        }
        let enabled = match handle.0 {
            19 | 20 => {
                matches!(page, 5 | 10 | 11 | 18) || (page == 0 && matches!(draft.model, 33 | 48))
            }
            21 | 22 => matches!(page, 5 | 7 | 8 | 10 | 11 | 18),
            _ => true,
        };
        *visible = if enabled && (handle.0 + i / 10 * 10 < count || handle.0 >= 10) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        *fill = paint(if handle.0 == i % 10 {
            if state.rejected {
                0xff5869
            } else {
                0x61ffdc
            }
        } else if handle.0 >= 10 {
            super::COLORS[page % 5]
        } else {
            0x637b98
        });
    }
    for (index, mut t) in &mut indicators {
        if let Some(&v) = draft.values(page).get(index.0 + i / 10 * 10) {
            let ratio = v / draft.step(page, index.0 + i / 10 * 10);
            t.translation = Val2::px(6. * ratio / (1. + ratio.abs()), 0.);
        }
    }
}

#[cfg(test)]
#[path = "editor/tests.rs"]
mod tests;
