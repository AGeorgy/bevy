//! Untimed fullscreen SDF stress scenes. Start with --count N.
//! 1/2/3 select 1k/10k/100k. Left/Right cycle six scenarios.
//! Up/Down double or halve the count. +/- adjust by one. Space pauses,
//! R returns to phase zero, F toggles fullscreen and Escape exits.
#[path = "../shared/sdf_ui/workload.rs"]
mod workload;
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(e) = workload::run(&args, false) {
        eprintln!("SDF stress: {e}");
        std::process::exit(1);
    }
}
