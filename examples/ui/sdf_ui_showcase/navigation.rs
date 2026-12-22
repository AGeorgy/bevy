use super::Vec2;

pub struct Navigation {
    pub offset: Vec2,
    pub zoom: f32,
    pub dragging: bool,
    pub selected: Option<usize>,
}
impl Default for Navigation {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            zoom: 1.,
            selected: None,
            dragging: false,
        }
    }
}
impl Navigation {
    pub fn pan(&mut self, delta: Vec2) {
        self.offset += delta;
    }
    pub fn zoom_at(&mut self, anchor: Vec2, factor: f32) {
        let next = (self.zoom * factor).clamp(0.1, 20.);
        self.offset = anchor + (self.offset - anchor) * (next / self.zoom);
        self.zoom = next;
    }
    pub fn reset_view(&mut self) {
        self.offset = Vec2::ZERO;
        self.zoom = 1.;
        self.dragging = false;
    }
}

impl Navigation {
    pub fn begin_drag(&mut self, hit: Option<usize>) {
        self.dragging = hit.is_some();
        if hit.is_some() {
            self.selected = hit;
        }
    }
    pub fn drag(&mut self, delta: Vec2, value: &mut f32) {
        if self.dragging {
            *value += delta.x / self.zoom;
        } else {
            self.pan(delta);
        }
    }
    pub fn pinch(&mut self, before: [Vec2; 2], after: [Vec2; 2]) {
        self.dragging = false;
        let span = before[0].distance(before[1]);
        if span > 0. {
            let from = (before[0] + before[1]) * 0.5;
            let to = (after[0] + after[1]) * 0.5;
            self.zoom_at(from, after[0].distance(after[1]) / span);
            self.pan(to - from);
        }
    }
}
