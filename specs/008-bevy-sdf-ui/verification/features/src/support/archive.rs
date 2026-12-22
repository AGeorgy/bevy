//! Optional, lossless frame archive for the correctness review.
use bevy::{prelude::Image, render::render_resource::TextureFormat};
use std::{fs::OpenOptions, io::Write, path::PathBuf};

pub fn save(image: &Image, name: &str) {
    let Some(dir) = std::env::var_os("SDF_EVIDENCE").map(PathBuf::from) else {
        return;
    };
    assert!(dir.is_absolute() && dir.is_dir());
    let path = dir.join(format!("{name}.rgba"));
    let mut bytes = image.data.clone().expect("Missing readback bytes");
    assert_eq!(
        bytes.len(),
        image.width() as usize * image.height() as usize * 4
    );
    match image.texture_descriptor.format {
        TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb => {}
        TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => {
            for pixel in bytes.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
        }
        other => panic!("Unexpected capture format {other:?}"),
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .unwrap();
    file.write_all(&bytes).unwrap();
    println!(
        "image {name} {} {} {:?}",
        image.width(),
        image.height(),
        image.texture_descriptor.format
    );
}
