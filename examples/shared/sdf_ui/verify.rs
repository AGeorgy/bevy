//! Input-only evidence. Never start the renderer or claim frame throughput.
use super::{
    args::{self, Case},
    fixtures::*,
    items, matched,
};
use std::path::Path;

pub fn verify(
    case: &Case,
    size: [u32; 2],
    path: &Path,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    viewport(size)?;
    let mut samples = Vec::new();
    for frame in [0, 150, 300, 450] {
        let (count, description, coverage) = match *case {
            Case::Matched(n) => {
                let data = matched::stimulus(n, size, frame)?;
                (data.items.len(), format!("{data:?}"), String::new())
            }
            _ => {
                let list = items(case, size, frame)?;
                let mut coverage = if let Case::Stress {
                    count, animated, ..
                } = *case
                {
                    let spread = overlap(&stress(count, 0, animated, size, frame)?, size)?;
                    let dense = overlap(&stress(count, 1, animated, size, frame)?, size)?;
                    if dense.ratio() <= spread.ratio() {
                        return Err("Dense overlap did not exceed spread overlap".into());
                    }
                    format!(
                        ",\"spread\":[{},{},{}],\"dense\":[{},{},{}]",
                        spread.incidences,
                        spread.occupied,
                        spread.ratio(),
                        dense.incidences,
                        dense.occupied,
                        dense.ratio()
                    )
                } else {
                    String::new()
                };
                if matches!(case, Case::Stress { .. } | Case::Diagnostic(_)) {
                    let mut lo = super::Vec2::splat(f32::INFINITY);
                    let mut hi = -lo;
                    for item in &list {
                        let reach = item.extent();
                        lo = lo.min(item.center - reach);
                        hi = hi.max(item.center + reach);
                    }
                    coverage.push_str(&format!(
                        ",\"bounds\":[{},{},{},{}]",
                        lo.x, lo.y, hi.x, hi.y
                    ));
                }
                (list.len(), format!("{list:?}"), coverage)
            }
        };
        // A reproducibility fingerprint for the same build and debug representation.
        let digest = description.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(1099511628211)
        });
        samples.push(format!(
            "{{\"frame\":{frame},\"actual\":{count},\"digest\":\"{digest:016x}\"{coverage}}}"
        ));
    }
    let id = match case {
        Case::Stress {
            count,
            distribution,
            animated,
        } => format!(
            "{count}-{}-{}",
            args::DISTRIBUTIONS[*distribution],
            if *animated { "animated" } else { "static" }
        ),
        Case::Diagnostic(s) | Case::Script(s) => s.clone(),
        Case::Matched(n) => format!("match-{n:02}"),
    };
    let requested = match case {
        Case::Stress { count, .. } => count.to_string(),
        _ => "null".into(),
    };
    let json=format!("{{\"version\":1,\"status\":\"inputs-only\",\"case\":\"{id}\",\"size\":{size:?},\"requested\":{requested},\"seed\":42,\"timings\":null,\"samples\":[{}]}}\n",samples.join(","));
    args::write_new(path, json.as_bytes())?;
    println!("Verified {id} inputs at {size:?}. No GPU draw or timing claimed.");
    Ok(())
}
