//! Report statistics. Durations are in milliseconds.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Tie,
    Faster,
    Slower,
    Incomparable,
    Inconclusive,
}
pub struct Summary {
    pub median: f64,
    pub p95: f64,
    pub in_budget: usize,
    pub count: usize,
}
impl Summary {
    pub fn passes(&self) -> bool {
        self.p95 <= 1000. / 60.
    }
}
pub fn summary(samples: &[f64]) -> Option<Summary> {
    if samples.is_empty() || samples.iter().any(|x| !x.is_finite() || *x <= 0.) {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let count = sorted.len();
    Some(Summary {
        median: sorted[count / 2].midpoint(sorted[(count - 1) / 2]),
        p95: sorted[count - 1 - count / 20],
        in_budget: sorted.iter().filter(|&&ms| ms <= 1000. / 60.).count(),
        count,
    })
}
pub fn valid(
    status: &str,
    independent: bool,
    requested: usize,
    actual: usize,
    frames: usize,
) -> bool {
    status == "complete" && independent && requested > 0 && requested == actual && frames > 0
}
pub fn compare(stock: &[(u8, f64)], candidate: &[(u8, f64)], matched: bool) -> Verdict {
    if !matched {
        return Verdict::Incomparable;
    }
    let middle = |runs: &[(u8, f64)]| {
        if runs.len() != 3 || !(1..=3).all(|n| runs.iter().any(|r| r.0 == n)) {
            return None;
        }
        summary(&runs.iter().map(|r| r.1).collect::<Vec<_>>()).map(|s| s.median)
    };
    let (Some(r), Some(c)) = (middle(stock), middle(candidate)) else {
        return Verdict::Inconclusive;
    };
    let e = stock.iter().map(|x| (x.1 - r).abs()).fold(0., f64::max);
    if e > 0.05 * r {
        Verdict::Inconclusive
    } else if c > r + e {
        Verdict::Slower
    } else if c < r - e {
        Verdict::Faster
    } else {
        Verdict::Tie
    }
}

/// Reject truncated repeats, including a gap large enough to hide a frame.
/// Samples are [monotonic start in seconds, completed frame in ms].
pub fn complete_window(samples: &[[f64; 2]]) -> bool {
    let mut previous = 0.;
    for &[start, ms] in samples {
        if !(0. ..30.).contains(&start)
            || !ms.is_finite()
            || ms <= 0.
            || ms >= 60000.
            || start < previous - 1e-8
            || start - previous > 0.010
        {
            return false;
        }
        previous = start + ms / 1000.;
    }
    previous >= 29.99
}
