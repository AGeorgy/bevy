//! Versioned comparison schedule from the benchmark contract, section A4.
pub const VERSION: u8 = 1;
pub fn cases(id: &str) -> Option<Vec<String>> {
    let names: &[&str] = match id {
        "B1" | "B2" | "B3" => &["diag-sparse", "diag-dense", "diag-lines", "smooth"],
        "B4" => {
            return Some(
                [1000, 10000, 100000]
                    .into_iter()
                    .flat_map(|count| {
                        ["spread100", "dense100", "dense50"]
                            .into_iter()
                            .flat_map(move |kind| {
                                ["static", "animated"]
                                    .map(|motion| format!("{count}-{kind}-{motion}"))
                            })
                    })
                    .collect(),
            )
        }
        _ if id.len() == 3 && id.starts_with('O') => match id[1..].parse::<u8>().ok()? {
            2..=7 => &["diag-sparse", "diag-dense", "scroll"],
            8..=13 => &["diag-panels", "scroll", "zoom", "diag-zoom"],
            14..=20 => &["diag-lines", "diag-dense", "smooth", "radius"],
            21..=26 => &["diag-sparse", "diag-dense", "100000-dense50-animated"],
            27..=34 => &[
                "diag-panels",
                "diag-lines",
                "diag-zoom",
                "100000-dense50-animated",
            ],
            _ => return None,
        },
        _ => return None,
    };
    Some(names.iter().map(ToString::to_string).collect())
}
pub fn sweep(id: &str) -> bool {
    matches!(id, "O07" | "O20" | "O34" | "B4")
}
pub fn eligible(active: bool, matched: bool, complete: bool) -> bool {
    active && matched && complete
}
