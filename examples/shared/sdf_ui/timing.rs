//! Times in monotonic seconds relative to the start of the first render.
#[derive(Debug, PartialEq)]
pub enum Phase {
    Ready,
    Warmup(f64),
    Sample(f64),
    Done,
}
#[derive(Default)]
pub struct Clock {
    last: f64,
    warm: Option<f64>,
    sample: Option<f64>,
}
impl Clock {
    pub fn complete(&mut self, now: f64) {
        self.last = now;
        if now - *self.warm.get_or_insert(now) >= 5. {
            self.sample.get_or_insert(now);
        }
    }
    pub fn stalled(&self, now: f64) -> bool {
        now - self.last >= 60.
    }
    pub fn phase(&self, now: f64) -> Phase {
        match (self.warm, self.sample) {
            (_, Some(t)) if now - t >= 30. => Phase::Done,
            (_, Some(t)) => Phase::Sample(now - t),
            (Some(t), None) => Phase::Warmup(now - t - 5.),
            _ => Phase::Ready,
        }
    }
}
