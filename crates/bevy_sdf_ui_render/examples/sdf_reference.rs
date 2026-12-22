//! Render an independent scalar reference into a new absolute DUMP file.
#[path = "../tests/support/oracle.rs"]
mod oracle;
use bevy_sdf_ui_render::capture::Capture;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request = Capture::parse(&std::env::args().skip(1).collect::<Vec<_>>())?;
    let path = std::env::var_os("DUMP").ok_or("Missing DUMP path")?;
    let [w, h] = request.size;
    let scale = f64::from(w.min(h)) / 32.;
    let time = f64::from(request.frame) / 60.;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(request.byte_len().ok_or("Invalid size")?)?;
    for j in 0..h {
        for i in 0..w {
            let x = (f64::from(i) + 0.5 - f64::from(w) * 0.5) / scale;
            let y = (f64::from(j) + 0.5 - f64::from(h) * 0.5) / scale;
            let rgba = oracle::reference(&request.case, x, y, scale, time);
            if !rgba.iter().all(|v| v.is_finite()) {
                return Err("Nonfinite reference sample".into());
            }
            bytes.extend(rgba.map(|v| (v.clamp(0., 1.) * 255. + 0.5) as u8));
        }
    }
    request.write(std::path::Path::new(&path), &bytes)?;
    Ok(())
}
