//! Optional, single-view diagnostic captures, independent of production timings.
use bevy_ecs::prelude::*;
use std::sync::Mutex;
/// Counters for one frame. Missing hardware counters stay absent.
#[derive(Default, Debug)]
pub struct Stages {
    /// CPU time inside extraction.
    pub extract_ns: u64,
    /// CPU preparation including uploads.
    pub prepare_ns: u64,
    /// CPU time writing storage buffers.
    pub upload_ns: u64,
    /// Encoded storage data, excluding driver alignment.
    pub bytes_uploaded: u64,
    /// CPU command encoding for all SDF passes.
    pub encode_ns: u64,
    /// Time waiting on isolated trial submissions.
    pub band_wait_ns: u64,
    /// Number of source and final passes.
    pub passes: usize,
    /// Number of fullscreen triangles drawn.
    pub draws: usize,
    /// Number of input shape records.
    pub candidates: usize,
    /// Number of entries completed by the encoder.
    pub entries: usize,
    /// GPU timestamp interval when available.
    pub gpu_ns: Option<u64>,
    /// Actual fragment evaluations, if counted.
    pub evaluations: Option<u64>,
}
/// Install in the render world for single-camera diagnostic runs only.
#[derive(Resource, Default)]
pub struct FrameProfile(Mutex<Stages>);
impl FrameProfile {
    /// Consume the previous frame before submitting another.
    pub fn take(&self) -> Stages {
        core::mem::take(&mut *self.0.lock().unwrap())
    }
    pub(crate) fn update(&self, f: impl FnOnce(&mut Stages)) {
        f(&mut self.0.lock().unwrap());
    }
}

/// Only for isolated offscreen trials with a single camera and no upstream draws.
/// Split unusually large full-screen scans into stoppable submissions. Every
/// band still evaluates every group. Never install on a shared view target.
#[derive(Resource)]
pub struct IsolatedTrial;
pub use crate::variants::{Experiment, TileStats};

pub use crate::variants::persistent::Stats as ReuseStats;

pub use crate::variants::lod::DisplayPolicy;
