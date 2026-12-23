//! Single-view experiments are opt-in. The normal renderer has no selector.
use bevy_ecs::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Untuned,
    Grid,
    Tree,
    Bounds,
    Direct,
    Empty,
    Dirty,
    Membership,
    Detail(lod::Policy),
    Persistent {
        partial: bool,
    },
    Tiles(grid::Side),
    Lists {
        parallel: bool,
    },
}
impl Mode {
    fn label(self) -> &'static str {
        match self {
            Self::Untuned => "untuned",
            Self::Grid => "o02-grid",
            Self::Tree => "o02-tree",
            Self::Persistent { partial: false } => "o09-layer",
            Self::Persistent { partial: true } => "o09-tiles",
            Self::Detail(p) => match p {
                lod::Policy::SimpleOnly => "o11-simple",
                lod::Policy::SilhouetteOnly => "o11-silhouette",
                lod::Policy::AggregateOnly => "o11-aggregate",
                lod::Policy::NegligibleOnly => "o11-negligible",
                lod::Policy::Extended => "o11-extended",
                lod::Policy::Auto => "o11-auto",
            },
            Self::Membership => "o10-membership",
            Self::Dirty => "o08-dirty",
            Self::Empty => "o07-empty",
            Self::Direct => "o06-tiled",
            Self::Bounds => "o03-bounds",
            Self::Lists { parallel: false } => "o05-serial",
            Self::Lists { parallel: true } => "o05-parallel",
            Self::Tiles(side) => match side.pixels() {
                8 => "o04-8",
                16 => "o04-16",
                32 => "o04-32",
                64 => "o04-64",
                _ => unreachable!(),
            },
        }
    }
}

/// A diagnostic selector for a single isolated render world.
#[derive(Resource, Default, Debug)]
pub struct Experiment {
    display: lod::DisplayPolicy,
    streaming: bool,
    reductions: [usize; 5],
    previous: bevy_ecs::entity::EntityHashMap<lod::Level>,
    tags: Vec<u8>,
    counts: [usize; 5],
    pub(crate) fixed: Option<&'static str>,
    pub(crate) crop: bool,
    pub(crate) patterns: bool,
    compact: bool,
    inspection: Option<&'static str>,
    pub(crate) inspected: bool,
    repeated: bool,
    pub(crate) pan: Option<pan_zoom::Policy>,
    requested: Mode,
    actual: Mode,
    rejected: usize,
    limits: Vec<Option<Rect>>,
    bounded: usize,
    grid: Option<grid::Grid>,
    tile_data: Option<TileStats>,
    cache: dirty::Cache,
    pub(crate) changes: Vec<bool>,
    pub(crate) kinds: [bool; 5],
}
/// Single-view tile classification before GPU submission.
#[derive(Clone, Copy, Debug)]
pub struct TileStats {
    /// Physical pixels per side, except on the partial right and bottom edges.
    pub side: u32,
    /// Number of tiles including empty cells.
    pub cells: usize,
    /// Changed instructions and refreshed tiles for incremental preparation.
    pub changes: Option<(usize, usize)>,
    /// Address insertions and removals, separate from pixel damage.
    pub membership_edits: Option<usize>,
    /// Effective transform, geometry, material, ordering and shading changes.
    pub change_kinds: Option<[bool; 5]>,
    /// Top-level counts for full, simple, silhouette, aggregate and zero coverage.
    pub detail: Option<[usize; 5]>,
    /// Total encoded storage-buffer payload in this view.
    pub upload_bytes: u64,
    /// Reduced polygons, polylines, adaptive curves, rejected subtrees and removed vertices.
    pub reductions: Option<[usize; 5]>,
    /// Reused, regenerated, shifted, resampled, settled and world-level hit pixels.
    pub pan_zoom: Option<[usize; 6]>,
    /// Grids, dots, indicators, dashes, endpoint variations and exhaustive fallback arrays.
    pub patterns: Option<[usize; 6]>,
    /// Descriptors, sparse replacements, descriptor bytes, explicit transforms.
    pub compact: Option<[usize; 4]>,
    /// Retained UI layer work, if available.
    pub reuse: Option<persistent::Stats>,
    /// Empty tile count and corresponding viewport pixels for early return.
    /// These are coverage counts, not avoided GPU fragment invocations.
    pub empty: Option<(usize, usize)>,
    /// Number of entry-to-tile links, including unrestricted expression steps.
    pub memberships: usize,
    /// Number of unrestricted entries retained in the interpreter.
    pub unrestricted: usize,
    /// Number of independently built tile-row bands.
    pub bands: usize,
    /// Number of expression steps indexed by each tile.
    pub entries: usize,
    /// GPU storage for the tile index and its parameters.
    pub bytes: usize,
    /// CPU classification and packing. Excludes GPU upload.
    pub build_ns: u64,
}
impl Experiment {
    /// Start with the control until the requested implementation runs.
    pub fn select(name: &str) -> Result<Self, &'static str> {
        let fixed = ["fx-full", "fx-geometry", "fx-effects", "fx-both"]
            .into_iter()
            .find(|&v| v == name);
        let pan = match name {
            "o12-shift" => Some(pan_zoom::Policy::Shift),
            "o12-resample" => Some(pan_zoom::Policy::Resample),
            "o12-world" => Some(pan_zoom::Policy::World),
            _ => None,
        };
        let inspection = [
            "inspect-raw",
            "inspect-raw-tiled",
            "inspect-exhausted",
            "inspect-exhausted-tiled",
        ]
        .into_iter()
        .find(|&v| v == name);
        let requested = match name {
            _ if inspection.is_some()=>if name.ends_with("-tiled"){Mode::Direct}else{Mode::Untuned},
            _ if fixed.is_some() || pan.is_some()=>Mode::Direct,
            "untuned" => Mode::Untuned,
            "o02-grid" => Mode::Grid,
            "o02-tree" => Mode::Tree,
            "o06-tiled" | "o13-patterns" | "o13-compact" => Mode::Direct,
            "o11-extended" => Mode::Detail(lod::Policy::Extended),
            "o11-simple"=>Mode::Detail(lod::Policy::SimpleOnly),
            "o11-silhouette"=>Mode::Detail(lod::Policy::SilhouetteOnly),
            "o11-aggregate"=>Mode::Detail(lod::Policy::AggregateOnly),
            "o11-negligible"=>Mode::Detail(lod::Policy::NegligibleOnly),
            "o11-auto"=>Mode::Detail(lod::Policy::Auto),
            "o10-membership" => Mode::Membership,
            "o08-dirty" => Mode::Dirty,
            "o09-layer" => Mode::Persistent { partial: false },
            "o09-tiles" => Mode::Persistent { partial: true },
            "o07-empty" => Mode::Empty,
            "o03-bounds" => Mode::Bounds,
            "o05-serial" => Mode::Lists { parallel: false },
            "o05-parallel" => Mode::Lists { parallel: true },
            "o04-8" | "o04-16" | "o04-32" | "o04-64" => {
                let pixels = name[4..].parse().map_err(|_| "Invalid tile width")?;
                Mode::Tiles(grid::Side::new(pixels).ok_or("Unsupported tile width")?)
            }
            _ => {
                return Err("Expected untuned, o02-grid, o02-tree, o03-bounds, o04-{8,16,32,64}, o05-serial, o05-parallel, o06-tiled, o07-empty, o08-dirty, o09-layer, o09-tiles o10-membership, o12-{shift,resample,world}, o13-patterns, o13-compact or o11-{simple,silhouette,aggregate,negligible,auto,extended}")
            }
        };
        Ok(Self {
            requested,
            inspection,
            fixed,
            patterns: name == "o13-patterns",
            compact: name == "o13-compact",
            pan,
            ..Self::default()
        })
    }
    /// Clear the selection and counters before the next extraction.
    pub fn restore(&mut self) {
        *self = Self::default();
    }
    /// Select a size policy without changing sampling, geometry or AA.
    pub fn set_display(&mut self, display: lod::DisplayPolicy) {
        self.display = display;
        self.previous.clear();
    }
    /// Compare streamed scenes without a retained single-draw texture.
    pub fn stream_only(&mut self) {
        self.streaming = true;
    }
    /// Name supplied by the experiment runner.
    pub fn requested(&self) -> &'static str {
        if let Some(mode) = self.inspection {
            return mode;
        }
        if self.compact {
            return "o13-compact";
        }
        if self.patterns {
            return "o13-patterns";
        }
        match self.pan {
            Some(pan_zoom::Policy::Shift) => "o12-shift",
            Some(pan_zoom::Policy::Resample) => "o12-resample",
            Some(pan_zoom::Policy::World) => "o12-world",
            None => self.fixed.unwrap_or(self.requested.label()),
        }
    }
    /// Executed implementation for this scene.
    pub fn actual(&self) -> &'static str {
        if let Some(mode) = self.inspection
            && self.inspected
            && self.actual == self.requested
            && (self.actual == Mode::Untuned || self.tiles().is_some())
        {
            return mode;
        }
        if self.actual == Mode::Direct {
            if self.tiles().is_some_and(|t| {
                t.pan_zoom.is_some()
                    || self.compact && t.compact.is_some_and(|c| c[0] > 0)
                    || self.patterns
                        && t.compact.is_some_and(|c| c[3] > 0)
                        && t.patterns.is_some_and(|c| c[..5].iter().any(|&v| v > 0))
            }) {
                self.requested()
            } else {
                self.fixed.unwrap_or(self.actual.label())
            }
        } else {
            self.actual.label()
        }
    }
    /// Missing support never counts as engagement.
    pub fn fallback(&self) -> Option<&'static str> {
        if self.inspection.is_some() && self.actual() != self.requested() {
            return Some("No matching hard inspection");
        }
        if (self.patterns || self.compact)
            && self.actual == Mode::Direct
            && self.actual() != self.requested()
        {
            return Some("No compatible procedural arrays");
        }
        if self.pan.is_some() && self.actual == Mode::Direct && self.requested() != self.actual() {
            return Some("Motion cache requires one unfiltered view of flat circles");
        }
        if self.actual == Mode::Dirty && self.actual != self.requested {
            return Some("Layer requires one unfiltered full-target draw");
        }
        if self.actual == Mode::Bounds
            && matches!(
                self.requested,
                Mode::Tiles(_)
                    | Mode::Lists { .. }
                    | Mode::Direct
                    | Mode::Empty
                    | Mode::Dirty
                    | Mode::Membership
                    | Mode::Detail(_)
                    | Mode::Persistent { .. }
            )
        {
            return Some("Tile index exceeds capacity");
        }
        (self.requested != self.actual).then_some("No compatible single view")
    }
    /// Top-level entries proven outside the viewport.
    pub fn rejected(&self) -> usize {
        self.rejected
    }
    /// Entries with a nontrivial coverage guard, separate from CPU rejections.
    pub fn bounded(&self) -> usize {
        self.bounded
    }
    /// Present only when the tile index was built for the current frame.
    pub fn tiles(&self) -> Option<TileStats> {
        self.tile_data
    }
    pub(crate) fn uploaded(&mut self, bytes: u64) {
        if let Some(stats) = self.tile_data.as_mut() {
            stats.upload_bytes = bytes;
        }
    }
    pub(crate) fn limits(&self) -> Option<&[Option<Rect>]> {
        (matches!(
            self.actual,
            Mode::Bounds
                | Mode::Tiles(_)
                | Mode::Lists { .. }
                | Mode::Direct
                | Mode::Empty
                | Mode::Dirty
                | Mode::Membership
                | Mode::Detail(_)
                | Mode::Persistent { .. }
        ) && (self.bounded > 0 || self.patterns || self.compact || self.repeated))
            .then_some(&self.limits)
    }
    /// Distinguish active guards from viewport-wide fallback.
    pub fn engaged(&self) -> bool {
        if self.inspection.is_some() {
            return self.fallback().is_none();
        }
        if self.patterns || self.compact {
            return self.fallback().is_none();
        }
        if self.pan.is_some() {
            return self
                .tiles()
                .and_then(|t| t.pan_zoom)
                .is_some_and(|p| p[0] > 0);
        }
        if matches!(self.requested, Mode::Detail(_)) {
            return self.detail()
                && self.tile_data.is_some()
                && self.counts[1..].iter().sum::<usize>() > 0;
        }
        if matches!(
            self.requested,
            Mode::Persistent { .. } | Mode::Membership | Mode::Detail(_)
        ) {
            return self
                .tile_data
                .and_then(|t| t.reuse)
                .is_some_and(|s| s.saved_pixels > 0);
        }
        if self.requested == Mode::Dirty {
            return self.tracks_changes()
                && self
                    .tile_data
                    .is_some_and(|t| t.changes.is_some_and(|(_, dirty)| dirty < t.cells));
        }
        if self.requested == Mode::Empty {
            return self.skips_empty()
                && self
                    .tile_data
                    .and_then(|t| t.empty)
                    .is_some_and(|(n, _)| n > 0);
        }
        if matches!(
            self.requested,
            Mode::Tiles(_)
                | Mode::Lists { .. }
                | Mode::Direct
                | Mode::Empty
                | Mode::Dirty
                | Mode::Membership
                | Mode::Detail(_)
                | Mode::Persistent { .. }
        ) {
            return self
                .tile_data
                .is_some_and(|t| t.memberships < t.cells * t.entries);
        }
        self.fallback().is_none() && (self.rejected > 0 || self.bounded > 0)
    }
}

mod bounds;
mod dirty;
mod empty;
mod grid;
mod lists;
pub(crate) mod lod;
pub(crate) mod pan_zoom;
pub(crate) mod patterns;
pub(crate) mod persistent;
mod tiled;
mod viewport;
use crate::extract::{Item, Leaf};
use bevy_math::{Rect, Vec2};
use bevy_sdf::Shape;

impl Experiment {
    pub(crate) fn begin(&mut self) {
        self.actual = Mode::Untuned;
        self.inspected = false;
        self.rejected = 0;
        self.limits.clear();
        self.bounded = 0;
        self.grid = None;
        self.tile_data = None;
        self.kinds = [false; 5];
        self.crop = false;
        self.repeated = false;
        self.reductions = [0; 5];
    }
    pub(crate) fn inspection_flags(&self) -> u32 {
        match self.inspection {
            Some(m) if m.starts_with("inspect-raw") => 4,
            Some(_) => 8,
            None => 0,
        }
    }
    pub(crate) fn reduce_blur(&self) -> bool {
        self.crop && self.reductions[1] > 0
    }
    pub(crate) fn detail(&self) -> bool {
        matches!(self.actual, Mode::Detail(_))
    }
    pub(crate) fn tag(&self, index: usize) -> u8 {
        self.tags[index]
    }
    fn select_detail(&mut self, policy: lod::Policy, leaves: &mut Vec<Leaf>) {
        use lod::Level;
        self.counts = [0; 5];
        self.tags.clear();
        self.tags.resize(leaves.len(), 0);
        let mut history = bevy_ecs::entity::EntityHashMap::default();
        let mut i = 0;
        while i < leaves.len() {
            let leaf = &leaves[i];
            if leaf.operand {
                i += 1;
                continue;
            }
            let mut level = Level::Full;
            if let Some((size, empty)) = eligible(leaf) {
                let paired = leaves.get(i + 1).is_some_and(|next| {
                    leaf.inverse == next.inverse && leaf.aa == next.aa
                        && matches!((&leaf.geometry, &next.geometry), (Item::Shape(a), Item::Shape(b)) if a == b)
                        && eligible(next).is_some()
                });
                level = lod::choose(
                    policy,
                    self.previous.get(&leaf.source).copied().unwrap_or_default(),
                    self.display.size(size),
                    paired,
                    empty,
                );
                history.insert(leaf.source, level);
            }
            self.counts[level as usize] += 1;
            self.tags[i] = match level {
                Level::Full => 0,
                Level::Simple => 1,
                Level::Silhouette => 2,
                Level::Aggregate => 3,
                Level::Negligible => 5,
            };
            if level == Level::Aggregate {
                i += 1;
                self.tags[i] = 4;
                self.counts[level as usize] += 1;
                history.insert(leaves[i].source, level);
            }
            i += 1;
        }
        if policy == lod::Policy::Extended {
            self.reduce(leaves, &mut history);
        }
        self.previous = history;
    }
    pub(crate) fn selective(&self) -> bool {
        matches!(self.actual, Mode::Membership | Mode::Detail(_))
    }
    pub(crate) fn tracks_changes(&self) -> bool {
        matches!(
            self.actual,
            Mode::Dirty | Mode::Membership | Mode::Detail(_) | Mode::Persistent { .. }
        )
    }
    pub(crate) fn record_patterns(&mut self, counts: [usize; 6], compact: [usize; 4]) {
        if let Some(t) = self.tile_data.as_mut() {
            if self.patterns || self.compact {
                t.patterns = Some(counts);
            }
            t.compact = Some(compact);
        }
    }
    pub(crate) fn record_motion(&mut self, counts: [usize; 6], mapped: bool) {
        if let Some(t) = self.tile_data.as_mut() {
            t.pan_zoom = Some(counts);
            if mapped {
                t.upload_bytes += 16;
            }
        }
    }
    pub(crate) fn persistent(&self) -> bool {
        if self.pan.is_some() {
            return self.actual == Mode::Direct;
        }
        if self.streaming {
            return false;
        }
        matches!(
            self.actual,
            Mode::Persistent { .. } | Mode::Membership | Mode::Detail(_)
        )
    }
    pub(crate) fn reuse_plan(&mut self, valid: bool) -> Option<persistent::Plan> {
        let partial = match self.actual {
            Mode::Persistent { partial } => partial,
            Mode::Membership | Mode::Detail(_) => true,
            _ => return None,
        };
        let plan = persistent::plan(self.grid?, &self.cache.dirty, valid, partial);
        self.tile_data.as_mut()?.reuse = Some(plan.stats);
        Some(plan)
    }
    pub(crate) fn full_redraw(&mut self) {
        if self.pan.is_none() {
            self.actual = Mode::Dirty;
        }
    }
    pub(crate) fn invalidate(&mut self) {
        self.cache = dirty::Cache::default();
    }
    pub(crate) fn direct(&self) -> bool {
        matches!(
            self.actual,
            Mode::Direct
                | Mode::Empty
                | Mode::Dirty
                | Mode::Membership
                | Mode::Detail(_)
                | Mode::Persistent { .. }
        )
    }
    pub(crate) fn skips_empty(&self) -> bool {
        matches!(
            self.actual,
            Mode::Empty
                | Mode::Dirty
                | Mode::Membership
                | Mode::Detail(_)
                | Mode::Persistent { .. }
        )
    }
    pub(crate) fn fallback_to_bounds(&mut self) {
        self.actual = Mode::Bounds;
    }
    pub(crate) fn uses_lists(&self) -> bool {
        matches!(self.actual, Mode::Lists { .. })
    }
    pub(crate) fn wants_tiles(&self) -> bool {
        self.grid.is_some()
    }
    pub(crate) fn pack_tiles(
        &mut self,
        styles: &mut Vec<bevy_math::Vec4>,
        origin: Vec2,
        max_vectors: usize,
        program: impl Iterator<Item = (usize, Option<usize>)>,
    ) -> bool {
        use bevy_math::Vec4;
        let Some(grid) = self.grid else {
            return false;
        };
        let started = std::time::Instant::now();
        let base = styles.len();
        // Header coordinates and indices are exact integers in float storage.
        let budget = max_vectors.saturating_sub(base + 1);
        let mut entries = self.limits.len();
        let mut changes = None;
        let mut membership_edits = None;
        let index = if base <= 1 << 24 && budget > 0 {
            // The neighboring lane used by screen derivatives needs its field
            // even when that lane falls in a different tile.
            let limits: Vec<_> = self
                .limits
                .iter()
                .map(|b| b.map(|r| r.inflate(1.)))
                .collect();
            if self.direct() {
                let (starts, support): (Vec<_>, Vec<_>) = program
                    .map(|(offset, guard)| (offset, guard.and_then(|id| limits[id])))
                    .unzip();
                entries = starts.len();
                if self.tracks_changes() {
                    self.cache.selective = self.selective();
                    let changed = &self.changes;
                    self.cache
                        .update(grid, origin, &support, &starts, budget, |i| {
                            changed.get(i).copied().unwrap_or(true)
                        })
                        .map(|(index, stats)| {
                            membership_edits = Some(stats.edits);
                            changes = Some((stats.changed, stats.dirty_tiles));
                            index
                        })
                } else {
                    tiled::build(grid, origin, &support, &starts, budget)
                }
            } else if let Mode::Lists { parallel } = self.actual {
                lists::build(grid, origin, &limits, budget, parallel)
            } else {
                grid.build(origin, &limits, budget)
            }
        } else {
            None
        };
        let Some(index) = index.filter(|m| styles.try_reserve_exact(m.words.len() + 1).is_ok())
        else {
            self.actual = Mode::Bounds;
            return false;
        };
        styles[0] = Vec4::new(origin.x, origin.y, grid.cols as f32, base as f32);
        styles.push(Vec4::new(
            grid.side.pixels() as f32,
            self.limits.len().div_ceil(64) as f32,
            0.,
            0.,
        ));
        styles.extend_from_slice(&index.words);
        self.tile_data = Some(TileStats {
            side: grid.side.pixels(),
            cells: grid.cols as usize * grid.rows as usize,
            memberships: index.memberships,
            reuse: None,
            pan_zoom: None,
            patterns: None,
            compact: None,
            changes,
            membership_edits,
            change_kinds: self.selective().then_some(self.kinds),
            upload_bytes: 0,
            detail: self.detail().then_some(self.counts),
            reductions: (self.crop || self.actual == Mode::Detail(lod::Policy::Extended))
                .then_some(self.reductions),
            empty: self.skips_empty().then(|| empty::count(grid, &index)),
            unrestricted: if self.direct() {
                0
            } else {
                self.limits.len() - self.bounded
            },
            bands: index.bands,
            entries,
            bytes: (index.words.len() + 1) * 16,
            build_ns: started.elapsed().as_nanos() as u64,
        });
        true
    }
    pub(crate) fn filter(&mut self, leaves: &mut Vec<Leaf>, size: Vec2) {
        let index = match self.requested {
            Mode::Untuned => return,
            Mode::Bounds
            | Mode::Tiles(_)
            | Mode::Lists { .. }
            | Mode::Direct
            | Mode::Empty
            | Mode::Dirty
            | Mode::Membership
            | Mode::Detail(_)
            | Mode::Persistent { .. } => {
                self.actual = self.requested;
                self.repeated =
                    self.actual == Mode::Direct && leaves.iter().any(|l| l.copies.is_some());
                if let Mode::Detail(policy) = self.actual {
                    self.select_detail(policy, leaves);
                }
                if let Mode::Tiles(side) = self.requested {
                    self.grid = grid::Grid::new(size.as_uvec2(), side);
                }
                if self.uses_lists() || self.direct() {
                    self.grid = grid::Grid::new(size.as_uvec2(), grid::Side::new(32).unwrap());
                }
                self.limits = leaves.iter().map(|leaf| guard(leaf, size)).collect();
                if self.direct() {
                    let mut first = 0;
                    for program in leaves.split_inclusive(|l| !l.operand) {
                        let end = first + program.len();
                        if program.len() > 1 {
                            self.limits[first..end].fill(compound_guard(program));
                        }
                        first = end;
                    }
                }
                if let Some(mode) = self.fixed {
                    self.crop = true;
                    let mut first = 0;
                    for program in leaves.split_inclusive_mut(|l| !l.operand) {
                        let end = first + program.len();
                        let Some(limit) =
                            fixed_panel(program, mode, size, self.display, &mut self.reductions)
                        else {
                            self.crop = false;
                            self.limits.fill(None);
                            break;
                        };
                        self.limits[first..end].fill(Some(limit));
                        first = end;
                    }
                }
                self.bounded = self.limits.iter().flatten().count();
                return;
            }
            Mode::Grid => viewport::Index::Grid,
            Mode::Tree => viewport::Index::Tree,
        };
        let bounds: Vec<_> = leaves.iter().map(coverage).collect();
        let mask = viewport::candidates(
            index,
            &bounds,
            Rect {
                min: Vec2::ZERO,
                max: size,
            },
        );
        let mut decisions = mask.into_iter();
        let before = leaves.len();
        leaves.retain(|_| decisions.next().unwrap());
        self.rejected = before - leaves.len();
        self.actual = self.requested;
    }
}

// Keep the proof in physical pixels. Dyadic translations and power-of-two
// scales make the local sample coordinates exact even after many shifts.
pub(crate) fn motion_frame(leaves: &[Leaf]) -> Option<pan_zoom::Frame> {
    let scale = leaves.first()?.inverse.matrix2.x_axis.x.recip();
    if !matches!(scale, 0.5 | 1.0 | 2.0) {
        return None;
    }
    let mut discs = Vec::with_capacity(leaves.len());
    for leaf in leaves {
        eligible(leaf)?;
        let Item::Shape(Shape::Circle(radius)) = &leaf.geometry else {
            return None;
        };
        let center = -leaf.inverse.translation * scale;
        if leaf.origin != Vec2::ZERO
            || leaf.aa.0.get() != 1.0
            || leaf.inverse.matrix2 != bevy_math::Mat2::from_diagonal(Vec2::splat(scale.recip()))
            || center.abs().max_element() > 65536.
            || (center * 2.).round() != center * 2.
            || radius.get() > 65536.
        {
            return None;
        }
        discs.push(pan_zoom::Disc {
            entity: leaf.source,
            center,
            radius: radius.get(),
            opacity: leaf.opacity,
            fill: leaf.fill,
        });
    }
    Some(pan_zoom::Frame { scale, discs })
}

// Only independent flat fills can bypass the general paint path. In
// particular, never infer stroke visibility from a small geometry bound.
fn eligible(leaf: &Leaf) -> Option<(f32, bool)> {
    if leaf.operand
        || leaf.stroke.is_some()
        || leaf.effects.is_some()
        || leaf.gradients.is_some()
        || leaf.lighting.is_some()
        || leaf.occlusion.is_some()
        || leaf.probe.is_some()
        || leaf.mask.is_some()
        || leaf.edits.is_some()
        || leaf.copies.is_some()
        || leaf.decoration.is_some()
        || !leaf.layers.is_empty()
        || !leaf.clips.rects()?.is_empty()
        || !matches!(leaf.inspection, bevy_sdf_ui::SdfInspection::Paint)
    {
        return None;
    }
    let radius = match &leaf.geometry {
        Item::Shape(Shape::Circle(r)) => r.get(),
        Item::Shape(Shape::Rectangle(w, h)) if w.get().min(h.get()) > 0. => {
            Vec2::new(w.get(), h.get()).length() * 0.5
        }
        _ => return None,
    };
    lod::project(leaf.inverse, radius, leaf.aa.0.get())
}

// All instructions in an eligible program share a single limit. For a
// similarity transform the scaled operand fields are 1-Lipschitz. Outside
// every operand, hard operations cannot reduce the smallest distance.
// Quadratic smoothing lowers it by at most k per join, including the final
// union of XOR's two differences. Allow the full 4k cutoff at every join.
fn compound_guard(program: &[Leaf]) -> Option<Rect> {
    let last = program.last()?;
    if last.operand || !matches!(last.geometry, Item::Finish) {
        return None;
    }
    expression_bounds(program, last.aa.0.get())
}
fn expression_bounds(program: &[Leaf], aa: f32) -> Option<Rect> {
    use bevy_sdf::composition::Profile;
    let last = program.last()?;
    let mut bounds: Option<Rect> = None;
    let mut reach = 2. + aa;
    for leaf in program {
        if leaf.stroke.is_some()
            || leaf.effects.is_some()
            || leaf.lighting.is_some()
            || leaf.occlusion.is_some()
            || leaf.edits.is_some()
            || leaf.copies.is_some()
            || leaf.mask.is_some()
            || leaf.probe.is_some()
            || leaf.decoration.is_some()
            || !matches!(leaf.inspection, bevy_sdf_ui::SdfInspection::Paint)
        {
            return None;
        }
        let m = leaf.inverse.matrix2;
        let scale = m.x_axis.length();
        if !(1e-4..=1e4).contains(&scale)
            || (scale - m.y_axis.length()).abs() > scale * 1e-5
            || m.x_axis.dot(m.y_axis).abs() > scale * scale * 1e-5
        {
            return None;
        }
        match &leaf.geometry {
            Item::Shape(
                shape @ (Shape::Circle(_)
                | Shape::Rectangle(..)
                | Shape::RoundedBox(_)
                | Shape::Polygon(_)),
            ) => {
                let r = shape.geometric_bounds(leaf.inverse.inverse())?;
                bounds = Some(bounds.map_or(r, |b| b.union(r)));
            }
            Item::Combine(join)
                if join.profile == Profile::Quadratic || join.strength.get() == 0. =>
            {
                reach += 4. * join.strength.get() / scale;
            }
            Item::Finish => {}
            _ => return None,
        }
    }
    let r = bounds?.inflate(reach);
    Some(Rect {
        min: r.min + last.origin,
        max: r.max + last.origin,
    })
}

// Do not truncate operands, even of finite smooth joins. Their distance and
// paint ownership can still affect a parent far beyond their own silhouette.
fn guard(leaf: &Leaf, size: Vec2) -> Option<Rect> {
    use bounds::{Query, Support};
    let Item::Shape(shape) = &leaf.geometry else {
        return None;
    };
    if leaf.mask.is_some()
        || leaf.copies.is_some()
        || leaf.decoration.is_some()
        || leaf.probe.is_some()
        || leaf.lighting.is_some()
        || leaf.occlusion.is_some()
    {
        return None;
    }
    let query = if leaf.operand || !matches!(leaf.inspection, bevy_sdf_ui::SdfInspection::Paint) {
        Query::Exact
    } else {
        Query::Coverage
    };
    let edits = leaf
        .edits
        .as_ref()
        .map_or(&[][..], |edits| edits.0.as_slice());
    let mut support = Support::new(shape, leaf.inverse.inverse(), edits)?;
    support.stroke = leaf.stroke;
    support.aa = leaf.aa;
    support.effects = leaf.effects;
    let mut r = support.extent(query)?;
    for clip in leaf.clips.rects()? {
        r = bounds::clip(r, clip.rect, clip.world_to_clip_local);
    }
    if r.min.cmple(Vec2::splat(0.5)).all() && r.max.cmpge(size - 0.5).all() {
        return None;
    }
    Some(Rect {
        min: r.min + leaf.origin,
        max: r.max + leaf.origin,
    })
}

// Restrict initial rejection to independently painted, unmodified contours.
// Preserve whole expression streams and all appearance with nonlocal support.
fn coverage(leaf: &Leaf) -> Option<Rect> {
    if leaf.operand
        || leaf.effects.is_some()
        || leaf.lighting.is_some()
        || leaf.mask.is_some()
        || leaf.edits.is_some()
        || leaf.copies.is_some()
        || leaf.decoration.is_some()
        || leaf.probe.is_some()
        || leaf.occlusion.is_some()
        || !matches!(leaf.inspection, bevy_sdf_ui::SdfInspection::Paint)
    {
        return None;
    }
    let Item::Shape(shape) = &leaf.geometry else {
        return None;
    };
    if !matches!(
        shape,
        Shape::Circle(_)
            | Shape::Rectangle(..)
            | Shape::RoundedBox(_)
            | Shape::Ellipse(..)
            | Shape::Polygon(_)
    ) {
        return None;
    }
    let t = leaf.inverse.inverse();
    let m = t.matrix2;
    let scale = m.x_axis.length();
    // General shear and anisotropic distance ramps require wider bounds.
    if !t.is_finite()
        || !(1e-4..=1e4).contains(&scale)
        || (scale - m.y_axis.length()).abs() > scale * 1e-5
        || m.x_axis.dot(m.y_axis).abs() > scale * scale * 1e-5
    {
        return None;
    }
    let bounds = shape.geometric_bounds(t)?;
    let width = leaf.stroke.map_or(0., |stroke| match stroke.width {
        bevy_sdf_ui::StrokeWidth::Scaled(w) => scale * w.get(),
        bevy_sdf_ui::StrokeWidth::Fixed(w) => w.get(),
    });
    let margin = 2. + 2. * (width + leaf.aa.0.get());
    Some(bounds.inflate(margin))
}

// Restrict the first subtree proof to the outermost hard subtraction.
// Its last cutter must be a complete nested union of two disks. Retain all
// operands when overlap, a stroke, an effect or an unsupported join is possible.
fn distant_cutter(program: &[Leaf]) -> Option<usize> {
    use bevy_sdf::composition::Boolean;
    let n = program.len();
    if n < 7
        || !matches!(program[n - 1].geometry, Item::Finish)
        || !matches!(program[n-2].geometry,Item::Combine(j) if j.operation==Boolean::Subtract && j.strength.get()==0.)
        || !matches!(program[n - 3].geometry, Item::Finish)
        || !matches!(program[n-4].geometry,Item::Combine(j) if j.operation==Boolean::Union && j.strength.get()==0.)
        || !program[n - 6..n - 4]
            .iter()
            .all(|l| matches!(l.geometry, Item::Shape(Shape::Circle(_))))
    {
        return None;
    }
    compound_guard(program)?;
    let base = expression_bounds(&program[..n - 6], 0.)?;
    let cutter = expression_bounds(&program[n - 6..n - 2], 0.)?;
    let margin = program[n - 1].aa.0.get() + 2.;
    let reach = base.inflate(margin);
    (reach.max.cmplt(cutter.min).any() || cutter.max.cmplt(reach.min).any()).then_some(n - 6)
}

impl Experiment {
    fn reduce(
        &mut self,
        leaves: &mut Vec<Leaf>,
        history: &mut bevy_ecs::entity::EntityHashMap<lod::Level>,
    ) {
        use bevy_sdf::PathKind;
        self.reductions = [0; 5];
        let mut removed = vec![false; leaves.len()];
        let mut first = 0;
        for program in leaves.split_inclusive_mut(|l| !l.operand) {
            let end = first + program.len();
            let start = first;
            first = end;
            let source = program.last().unwrap().source;
            let previous = self.previous.get(&source) == Some(&lod::Level::Simple);
            let threshold = if previous { 10. } else { 8. };
            let Item::Shape(shape) = &program[0].geometry else {
                continue;
            };
            if !matches!(
                shape,
                Shape::Circle(_) | Shape::Polygon(_) | Shape::Polyline(_) | Shape::Path(_)
            ) {
                continue;
            }
            let Some(rect) = shape.geometric_bounds(program[0].inverse.inverse()) else {
                continue;
            };
            let size = self.display.size(rect.size().max_element());
            if !size.is_finite() || size <= 0. || size > threshold {
                continue;
            }
            if program.len() > 1 {
                let Some(cut) = distant_cutter(program) else {
                    continue;
                };
                removed[start + cut..end - 1].fill(true);
                self.reductions[3] += 1;
            } else {
                let leaf = &mut program[0];
                if leaf.operand
                    || leaf.effects.is_some()
                    || leaf.lighting.is_some()
                    || leaf.occlusion.is_some()
                    || leaf.gradients.is_some()
                    || leaf.mask.is_some()
                    || leaf.edits.is_some()
                    || leaf.copies.is_some()
                    || leaf.probe.is_some()
                    || leaf.decoration.is_some()
                    || !matches!(leaf.inspection, bevy_sdf_ui::SdfInspection::Paint)
                    || lod::project(leaf.inverse, 1., leaf.aa.0.get()).is_none()
                {
                    continue;
                }
                let Item::Shape(shape) = &mut leaf.geometry else {
                    continue;
                };
                match shape {
                    Shape::Polygon(_) | Shape::Polyline(_) => {
                        let (p, r) = match shape {
                            Shape::Polygon(poly) => (poly.vertices(), None),
                            Shape::Polyline(line) => (line.points(), Some(line.radius())),
                            _ => unreachable!(),
                        };
                        let points = lod::simplify(p);
                        let saved = p.len() - points.len();
                        if saved == 0 {
                            continue;
                        }
                        let points: Vec<_> = points.into_iter().map(|v| v.to_array()).collect();
                        let new = if let Some(radius) = r {
                            Shape::polyline(&points, radius)
                        } else {
                            Shape::polygon(&points)
                        };
                        let Ok(new) = new else {
                            continue;
                        };
                        *shape = new;
                        self.reductions[usize::from(r.is_some())] += 1;
                        self.reductions[4] += saved;
                    }
                    Shape::Path(path)
                        if matches!(path.kind(), PathKind::Quadratic(_))
                            && path.radius() == 0.
                            && leaf.stroke.is_some_and(|s| {
                                matches!(s.width, bevy_sdf_ui::StrokeWidth::Scaled(_))
                            }) =>
                    {
                        self.tags[start] = 6;
                        self.reductions[2] += 1;
                    }
                    _ => continue,
                }
            }
            history.insert(source, lod::Level::Simple);
            self.counts[0] -= 1;
            self.counts[1] += 1;
        }
        let mut i = 0;
        leaves.retain(|_| {
            let keep = !removed[i];
            i += 1;
            keep
        });
        let mut j = 0;
        self.tags.retain(|_| {
            let keep = !removed[j];
            j += 1;
            keep
        });
    }
}

// Restricted to the fixed comparison fixture. The clip plus all source
// taps must lie inside a 128px crop centered on this compound.
fn fixed_panel(
    program: &mut [Leaf],
    mode: &str,
    size: Vec2,
    display: lod::DisplayPolicy,
    stats: &mut [usize; 5],
) -> Option<Rect> {
    let last = program.last()?;
    if !matches!(last.geometry, Item::Finish)
        || last.operand
        || last.effects?.blur.get() != 4.25
        || last.stroke.is_none()
        || last.gradients.is_none()
        || last.lighting.is_none()
    {
        return None;
    }
    let t = last.inverse.inverse();
    let scale = t.matrix2.x_axis.x;
    if !(0.5..=1.).contains(&scale)
        || t.matrix2 != bevy_math::Mat2::from_diagonal(Vec2::splat(scale))
    {
        return None;
    }
    let clip = last.clips.rects()?.first()?;
    let limit = bounds::clip(
        Rect {
            min: Vec2::ZERO,
            max: size,
        },
        clip.rect,
        clip.world_to_clip_local,
    );
    let center = t.translation;
    if (limit.min - center).abs().max_element() > 54.
        || (limit.max - center).abs().max_element() > 54.
    {
        return None;
    }
    let extent = Rect {
        min: limit.min + last.origin,
        max: limit.max + last.origin,
    };
    let small = display.size(56. * scale) <= 32.;
    stats[2] += 1;
    if small && matches!(mode, "fx-geometry" | "fx-both") {
        for leaf in program {
            if let Item::Shape(Shape::Polygon(p)) = &leaf.geometry {
                let points = lod::simplify(p.vertices());
                if points.len() < p.vertices().len() {
                    let new =
                        Shape::polygon(&points.iter().map(Vec2::to_array).collect::<Vec<_>>())
                            .ok()?;
                    stats[3] += p.vertices().len() - points.len();
                    stats[0] += 1;
                    leaf.geometry = Item::Shape(new);
                    break;
                }
            }
        }
    }
    if small && scale == 0.5 && matches!(mode, "fx-effects" | "fx-both") {
        stats[1] += 1;
    }
    Some(extent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_sdf_ui::{SdfStroke, StrokeWidth};

    fn offscreen(stack: u32) -> Leaf {
        Leaf {
            source: Entity::PLACEHOLDER,
            stack,
            decoration: None,
            copies: None,
            probe: None,
            inspection: Default::default(),
            size: Vec2::splat(4.),
            mask: None,
            edits: None,
            gradients: None,
            occlusion: None,
            mode: Default::default(),
            lighting: None,
            effects: None,
            layers: vec![],
            inverse: bevy_math::Affine2::from_translation(Vec2::new(8., -10.)),
            origin: Vec2::ZERO,
            geometry: Item::Shape(Shape::circle(2.).unwrap()),
            operand: false,
            hard_paint: false,
            approximate: false,
            opacity: 1.,
            fill: Some(Default::default()),
            stroke: None,
            aa: Default::default(),
            clips: Default::default(),
        }
    }

    #[test]
    fn cutter_subtree_must_be_proven_disjoint() {
        use bevy_sdf::composition::{Boolean, Join};
        let mut group: Vec<_> = (0..9).map(offscreen).collect();
        for leaf in &mut group[..8] {
            leaf.operand = true;
        }
        for i in [2, 7] {
            group[i].geometry = Item::Combine(Join {
                operation: Boolean::Subtract,
                ..Default::default()
            });
        }
        group[5].geometry = Item::Combine(Join::default());
        group[6].geometry = Item::Finish;
        group[8].geometry = Item::Finish;
        assert_eq!(distant_cutter(&group), None);
        for leaf in &mut group[3..5] {
            leaf.inverse.translation.x -= 30.;
        }
        assert_eq!(distant_cutter(&group), Some(3));
        group[8].stroke = Some(Default::default());
        assert_eq!(distant_cutter(&group), None);
        group[8].stroke = None;
        group[7].geometry = Item::Combine(Join::default());
        assert_eq!(distant_cutter(&group), None);
    }

    #[test]
    fn protected_shapes_and_broken_pairs_restore_detail() {
        let mut leaves: Vec<_> = (0..7).map(offscreen).collect();
        for (i, l) in leaves.iter_mut().enumerate() {
            l.source = Entity::from_raw_u32(i as u32).unwrap();
        }
        leaves[2].stroke = Some(SdfStroke {
            width: StrokeWidth::Scaled(0.25_f32.try_into().unwrap()),
            ..Default::default()
        });
        leaves[3].effects = Some(Default::default());
        leaves[4].operand = true;
        leaves[5].inspection = bevy_sdf_ui::SdfInspection::Distance;
        leaves[6].geometry = Item::Shape(Shape::segment([0., 0.], [1., 0.], 0.).unwrap());
        let mut e = Experiment::select("o11-auto").unwrap();
        e.select_detail(lod::Policy::Auto, &mut leaves);
        assert_eq!(e.tags, [3, 4, 0, 0, 0, 0, 0]);
        leaves[1].inverse.translation.x += 1.;
        e.select_detail(lod::Policy::Auto, &mut leaves);
        assert_eq!(e.tags, [2, 2, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn direct_tiles_include_or_exclude_a_whole_smooth_expression() {
        use bevy_sdf::composition::Join;
        let mut leaves: Vec<_> = (0..4).map(offscreen).collect();
        for leaf in &mut leaves[..3] {
            leaf.operand = true;
        }
        leaves[0].inverse = bevy_math::Affine2::from_translation(-Vec2::new(25., 16.));
        leaves[1].inverse = bevy_math::Affine2::from_translation(-Vec2::new(27., 16.));
        leaves[2].geometry = Item::Combine(Join {
            strength: 4_f32.try_into().unwrap(),
            ..Default::default()
        });
        leaves[3].geometry = Item::Finish;
        let mut e = Experiment::select("o06-tiled").unwrap();
        e.filter(&mut leaves, Vec2::new(128., 32.));
        assert_eq!(e.bounded(), 4);
        let guards = e.limits().unwrap();
        assert!(guards.iter().all(|r| *r == guards[0]));
        assert!(guards[0].unwrap().max.x > 32.);
        let mut styles = vec![bevy_math::Vec4::ZERO];
        assert!(e.pack_tiles(&mut styles, Vec2::ZERO, 100, (0..4).map(|i| (i, Some(i)))));
        assert_eq!(e.tiles().unwrap().memberships, 8);
        leaves[3].stroke = Some(SdfStroke::default());
        e.begin();
        e.filter(&mut leaves, Vec2::new(128., 32.));
        assert!(e.limits().is_none());
    }

    #[test]
    fn early_return_requires_a_wholly_empty_tile() {
        let mut mode = Experiment::select("o07-empty").unwrap();
        let mut leaves = vec![offscreen(0), offscreen(1)];
        for (i, leaf) in leaves.iter_mut().enumerate() {
            leaf.inverse =
                bevy_math::Affine2::from_translation(-Vec2::new(16. + i as f32 * 32., 16.));
        }
        let mut run = |leaves: &mut Vec<Leaf>| {
            mode.begin();
            mode.filter(leaves, Vec2::new(64., 32.));
            let mut styles = vec![bevy_math::Vec4::ZERO];
            assert!(mode.pack_tiles(
                &mut styles,
                Vec2::ZERO,
                20,
                (0..leaves.len()).map(|i| (i, Some(i)))
            ));
            (mode.engaged(), mode.tiles().unwrap().empty)
        };
        // One candidate per tile still leaves no empty cells.
        assert_eq!(run(&mut leaves), (false, Some((0, 0))));
        leaves.pop();
        assert_eq!(run(&mut leaves), (true, Some((1, 1024))));
        leaves[0].inverse = bevy_math::Affine2::from_translation(Vec2::splat(100.));
        assert_eq!(run(&mut leaves), (true, Some((2, 2048))));
    }

    #[test]
    fn one_tile_covering_every_entry_is_inactive() {
        let mut e = Experiment::select("o04-64").unwrap();
        let mut leaves = vec![offscreen(0)];
        leaves[0].inverse = bevy_math::Affine2::from_translation(-Vec2::splat(18.));
        e.filter(&mut leaves, Vec2::splat(50.));
        let mut styles = vec![bevy_math::Vec4::ZERO];
        assert!(e.pack_tiles(&mut styles, Vec2::ZERO, 10, core::iter::empty()));
        assert_eq!(e.tiles().unwrap().memberships, 1);
        assert!(!e.engaged());
    }

    #[test]
    fn list_capacity_failure_preserves_the_original_scene() {
        for name in ["o05-serial", "o05-parallel"] {
            let mut experiment = Experiment::select(name).unwrap();
            let mut leaves = vec![offscreen(0), offscreen(1)];
            experiment.filter(&mut leaves, Vec2::new(193., 97.));
            let mut styles = vec![bevy_math::Vec4::ZERO];
            assert!(!experiment.pack_tiles(&mut styles, Vec2::ZERO, 4, core::iter::empty()));
            assert_eq!(experiment.actual(), "o03-bounds");
            assert!(experiment.fallback().is_some());
            assert_eq!(styles, [bevy_math::Vec4::ZERO]);
            assert_eq!(experiment.limits().unwrap().len(), 2);
            assert_eq!(experiment.rejected(), 0);
            assert!(!experiment.engaged());
        }
    }

    #[test]
    fn tile_capacity_failure_returns_to_complete_bounds_without_partial_data() {
        let mut e = Experiment::select("o04-8").unwrap();
        let mut leaves = vec![offscreen(0)];
        e.filter(&mut leaves, Vec2::new(131., 67.));
        let mut styles = vec![bevy_math::Vec4::ZERO];
        assert!(!e.pack_tiles(&mut styles, Vec2::ZERO, 1, core::iter::empty()));
        assert_eq!(styles, [bevy_math::Vec4::ZERO]);
        assert_eq!(e.actual(), "o03-bounds");
        assert!(e.fallback().is_some());
        assert!(!e.engaged());
        assert!(e.tiles().is_none());
        e.begin();
        e.filter(&mut leaves, Vec2::new(131., 67.));
        assert!(e.pack_tiles(&mut styles, Vec2::ZERO, 1000, core::iter::empty()));
        assert_eq!(e.tiles().unwrap().cells, 17 * 9);
        assert!(e.engaged());
        e.restore();
        assert!(e.tiles().is_none());
    }

    #[test]
    fn coverage_guards_do_not_reject_operands_or_count_as_removed_entries() {
        let mut selection = Experiment::select("o03-bounds").unwrap();
        let mut leaves: Vec<_> = (0..5).map(offscreen).collect();
        leaves[0].origin = Vec2::new(200., 120.);
        leaves[1].operand = true;
        leaves[2].inspection = bevy_sdf_ui::SdfInspection::Distance;
        leaves[3].effects = Some(bevy_sdf_ui::SdfEffects {
            blur: 4_f32.try_into().unwrap(),
            ..Default::default()
        });
        leaves[4].edits = Some(bevy_sdf_ui::SdfModifiers(vec![
            bevy_sdf::modifiers::Modifier::grid([10.; 2], [0.; 2]).unwrap(),
        ]));
        selection.filter(&mut leaves, Vec2::splat(128.));
        assert_eq!(selection.bounded(), 1);
        assert!(selection.limits().unwrap()[0]
            .unwrap()
            .contains(Vec2::new(192., 130.)));
        assert_eq!(selection.rejected(), 0);
        assert_eq!(leaves.len(), 5);
        selection.begin();
        assert!(selection.limits().is_none());
        assert!(!selection.engaged());
    }

    #[test]
    fn only_proven_exclusions_are_counted_and_restoration_is_clean() {
        for name in ["o02-tree", "o02-grid"] {
            let mut experiment = Experiment::select(name).unwrap();
            let mut leaves: Vec<_> = (0..4).map(offscreen).collect();
            leaves[1].stroke = Some(SdfStroke {
                width: StrokeWidth::Scaled(16f32.try_into().unwrap()),
                ..Default::default()
            });
            leaves[2].effects = Some(Default::default());
            leaves[3].operand = true;
            experiment.filter(&mut leaves, Vec2::splat(128.));
            assert_eq!(
                leaves.iter().map(|l| l.stack).collect::<Vec<_>>(),
                [1, 2, 3]
            );
            assert_eq!(experiment.actual(), name);
            assert!(experiment.engaged());
            assert_eq!(experiment.rejected(), 1);
            experiment.begin();
            assert!(experiment.fallback().is_some());
            assert_eq!(experiment.rejected(), 0);
            experiment.restore();
            let mut fresh = vec![offscreen(0)];
            experiment.filter(&mut fresh, Vec2::splat(128.));
            assert_eq!(fresh.len(), 1);
            assert!(!experiment.engaged());
        }
    }

    #[test]
    fn unsupported_unlimited_operand_only_removes_its_own_result() {
        let mut bad = offscreen(2);
        bad.geometry = Item::Shape(Shape::parabola(1.).unwrap());
        bad.copies = Some(bevy_sdf_ui::SdfCopies(
            bevy_sdf::modifiers::Repetition::row(5., false, false).unwrap(),
        ));
        let mut items = vec![offscreen(0), offscreen(1), bad];
        crate::extract::check_patterns(&mut items, 1);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].stack, 0);
        let mut repaired = offscreen(2);
        repaired.copies = Some(bevy_sdf_ui::SdfCopies(
            bevy_sdf::modifiers::Repetition::row(5., false, false).unwrap(),
        ));
        items.push(repaired);
        crate::extract::check_patterns(&mut items, 1);
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn selectors_do_not_claim_reductions_for_a_mismatched_representation() {
        for (selector, receipt) in [
            ("o13-patterns", [1, 0, 64, 0]),
            ("o13-compact", [0, 0, 0, 16]),
        ] {
            let mut experiment = Experiment::select(selector).unwrap();
            let mut leaves = vec![offscreen(0)];
            let mut styles = vec![bevy_math::Vec4::ZERO];
            experiment.filter(&mut leaves, Vec2::splat(32.));
            assert!(experiment.pack_tiles(
                &mut styles,
                Vec2::ZERO,
                100,
                [(0, Some(0))].into_iter()
            ));
            experiment.record_patterns([0, 1, 0, 0, 0, 0], receipt);
            assert!(!experiment.engaged());
            assert!(experiment.fallback().is_some());
        }
    }
}
