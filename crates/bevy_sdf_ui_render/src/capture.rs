//! Shared capture transport only. Geometry and paint are evaluated independently.
use std::{
    fs::OpenOptions,
    io::{self, Write},
    path::Path,
};
/// Immutable identity of a requested still frame.
#[derive(Clone, Debug)]
pub struct Capture {
    /// Named audit case.
    pub case: String,
    /// Physical output dimensions.
    pub size: [u32; 2],
    /// Fixed 60 Hz phase index.
    pub frame: u32,
}
impl Capture {
    /// Parse `--capture-v1 CASE --size WxH --frame J`.
    pub fn parse(args: &[String]) -> Result<Self, &'static str> {
        let [flag, case, s, size, f, frame] = args else {
            return Err("Expected --capture-v1 CASE --size WxH --frame J");
        };
        if flag != "--capture-v1" || s != "--size" || f != "--frame" {
            return Err("Invalid capture arguments");
        }
        if !matches!(
            case.as_str(),
            "audit-01"
                | "audit-02"
                | "audit-03"
                | "audit-04a"
                | "audit-04b"
                | "audit-05"
                | "audit-06"
                | "audit-07"
                | "audit-08"
                | "audit-09"
                | "audit-10"
                | "audit-11"
                | "audit-12"
                | "audit-13"
                | "audit-14"
                | "audit-15"
        ) {
            return Err("Unknown audit case");
        }
        let (w, h) = size.split_once('x').ok_or("Expected WxH")?;
        let size = [
            w.parse().map_err(|_| "Invalid width")?,
            h.parse().map_err(|_| "Invalid height")?,
        ];
        let capture = Self {
            case: case.clone(),
            size,
            frame: frame.parse().map_err(|_| "Invalid frame")?,
        };
        capture.byte_len().ok_or("Invalid capture dimensions")?;
        Ok(capture)
    }
    /// Byte count for packed rows without trailing alignment.
    pub fn byte_len(&self) -> Option<usize> {
        let [w, h] = self.size;
        (w as usize)
            .checked_mul(h as usize)?
            .checked_mul(4)
            .filter(|&n| n > 0 && n <= isize::MAX as usize)
    }
    /// Create a new packed RGBA8 file. Existing captures are never overwritten.
    pub fn write(&self, path: &Path, rgba: &[u8]) -> io::Result<()> {
        if !path.is_absolute() || self.byte_len() != Some(rgba.len()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected an absolute DUMP path and one packed RGBA8 frame",
            ));
        }
        let mut output = OpenOptions::new().create_new(true).write(true).open(path)?;
        if let Err(e) = output.write_all(rgba).and_then(|()| output.flush()) {
            drop(output);
            let _ = std::fs::remove_file(path);
            return Err(e);
        }
        Ok(())
    }
}
