//! Shared untimed input contract. A capture runs in its own application.
use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Case {
    Stress {
        count: usize,
        distribution: usize,
        animated: bool,
    },
    Diagnostic(String),
    Matched(u8),
    Script(String),
}
pub const DISTRIBUTIONS: [&str; 3] = ["spread100", "dense100", "dense50"];
fn positive(value: &str) -> Result<usize, &'static str> {
    if !value.bytes().all(|c| c.is_ascii_digit()) {
        return Err("Expected decimal digits");
    }
    value
        .parse()
        .ok()
        .filter(|&n| n > 0)
        .ok_or("Expected a positive count")
}
impl Case {
    pub fn parse(id: &str, show: bool) -> Result<Self, &'static str> {
        if show {
            return match id {
                "scroll" | "zoom" | "radius" | "smooth" => Ok(Self::Script(id.into())),
                _ => Err("Unknown showcase script"),
            };
        }
        if matches!(
            id,
            "diag-sparse" | "diag-dense" | "diag-lines" | "diag-zoom" | "diag-panels"
        ) {
            return Ok(Self::Diagnostic(id.into()));
        }
        if let Some(n) = id.strip_prefix("match-")
            && n.len() == 2
            && (1..=10).contains(&positive(n)?)
        {
            return Ok(Self::Matched(positive(n)? as u8));
        }
        let mut fields = id.split('-');
        let count = positive(fields.next().unwrap_or_default())?;
        let name = fields.next().ok_or("Missing distribution")?;
        let distribution = DISTRIBUTIONS
            .iter()
            .position(|&s| s == name)
            .ok_or("Unknown distribution")?;
        let animated = match fields.next() {
            Some("animated") => true,
            Some("static") => false,
            _ => return Err("Unknown motion"),
        };
        if fields.next().is_some() {
            return Err("Unexpected case suffix");
        }
        Ok(Self::Stress {
            count,
            distribution,
            animated,
        })
    }
}
#[derive(Debug)]
pub enum Request {
    Interactive(usize),
    Capture {
        case: Case,
        size: [u32; 2],
        frame: u32,
    },
    Verify {
        case: Case,
        size: Option<[u32; 2]>,
        path: PathBuf,
    },
}
fn dimensions(s: &str) -> Result<[u32; 2], &'static str> {
    let (w, h) = s.split_once('x').ok_or("Expected WxH")?;
    let side = |s| u32::try_from(positive(s)?).map_err(|_| "Size too large");
    let size = [side(w)?, side(h)?];
    if size.iter().any(|&v| v > 16384) {
        return Err("Size exceeds the fixture capture limit");
    }
    if size.iter().any(|&v| v <= 160) {
        return Err("Both dimensions must exceed 160");
    }
    Ok(size)
}
impl Request {
    pub fn parse(args: &[String], show: bool) -> Result<Self, &'static str> {
        const USAGE: &str = concat!(
            "Expected --count N, --capture-v1 CASE --size WxH --frame J ",
            "or --verify-v1 CASE --size WxH|native --report PATH"
        );
        match args {
            [] => Ok(Self::Interactive(1000)),
            [flag, count] if flag == "--count" && !show => Ok(Self::Interactive(positive(count)?)),
            [flag, id, s, size, f, frame]
                if flag == "--capture-v1" && s == "--size" && f == "--frame" =>
            {
                let frame = frame.parse::<u32>().map_err(|_| "Invalid frame")?;
                if frame >= 1800 {
                    return Err("Expected a replay frame in 0..1800");
                }
                Ok(Self::Capture {
                    case: Case::parse(id, show)?,
                    size: dimensions(size)?,
                    frame,
                })
            }
            [flag, id, s, size, r, path]
                if flag == "--verify-v1" && s == "--size" && r == "--report" =>
            {
                let path = PathBuf::from(path);
                if !path.is_absolute() || path.exists() {
                    return Err("Expected a new absolute report path");
                }
                let size = if size == "native" {
                    None
                } else {
                    Some(dimensions(size)?)
                };
                Ok(Self::Verify {
                    case: Case::parse(id, show)?,
                    size,
                    path,
                })
            }
            [flag, ..] if flag == "--bench-v1" => Err(
                "Timing unavailable before correctness review. Use --verify-v1 for input checks.",
            ),
            _ => Err(USAGE),
        }
    }
}
pub fn write_new(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if !path.is_absolute() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?
        .write_all(data)
}
pub struct Controls {
    pub count: usize,
    pub phase: f64,
    pub cancelled: bool,
}
impl Controls {
    pub fn new(count: usize) -> Self {
        Self {
            count,
            phase: 0.,
            cancelled: false,
        }
    }
    pub fn reset(&mut self) {
        self.phase = 0.;
    }
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }
}
