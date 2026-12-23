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
    short: bool,
    last: f64,
    warm: Option<f64>,
    sample: Option<f64>,
}
impl Clock {
    pub fn screen() -> Self {
        Self {
            short: true,
            ..Self::default()
        }
    }
    pub fn warmup(&self) -> u64 {
        if self.short {
            1
        } else {
            5
        }
    }
    pub fn interval(&self) -> u64 {
        if self.short {
            3
        } else {
            30
        }
    }
    pub fn timeout(&self) -> u64 {
        if self.short {
            8
        } else {
            60
        }
    }
    pub fn complete(&mut self, now: f64) {
        self.last = now;
        if now - *self.warm.get_or_insert(now) >= self.warmup() as f64 {
            self.sample.get_or_insert(now);
        }
    }
    pub fn stalled(&self, now: f64) -> bool {
        now - self.last >= self.timeout() as f64
    }
    pub fn phase(&self, now: f64) -> Phase {
        match (self.warm, self.sample) {
            (_, Some(t)) if now - t >= self.interval() as f64 => Phase::Done,
            (_, Some(t)) => Phase::Sample(now - t),
            (Some(t), None) => Phase::Warmup(now - t - self.warmup() as f64),
            _ => Phase::Ready,
        }
    }
}
