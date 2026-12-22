use super::Vec2;

pub struct Navigation {
    pub offset: Vec2,
    pub zoom: f32,
    pub selected: Option<usize>,
}
impl Default for Navigation {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            zoom: 1.,
            selected: None,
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
    }
}
