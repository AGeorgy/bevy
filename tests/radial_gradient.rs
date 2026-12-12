//! Old named gradients omitted the newly added offset.
#![cfg(feature = "bevy_ui")]
use bevy::{prelude::*, reflect::structs::DynamicStruct};

#[test]
fn old_reflected_gradient() {
    let gradient = RadialGradient {
        position: UiPosition::LEFT,
        stops: vec![Color::WHITE.into(), Color::BLACK.into()],
        ..default()
    };
    let mut old = DynamicStruct::default();
    old.insert("position", gradient.position);
    old.insert("color_space", gradient.color_space);
    old.insert("shape", gradient.shape);
    old.insert("stops", gradient.stops.clone());
    assert_eq!(RadialGradient::from_reflect(&old), Some(gradient));
}

#[cfg(feature = "serialize")]
#[test]
fn named_ron_and_round_trip() {
    let mut gradient = RadialGradient {
        position: UiPosition::RIGHT,
        ..default()
    };
    let named = ron::to_string(&gradient).unwrap();
    let mut legacy = named.clone();
    legacy.replace_range(
        legacy.find("focal_offset:").unwrap()..legacy.find("shape:").unwrap(),
        "",
    );
    assert_eq!(ron::from_str::<RadialGradient>(&legacy).unwrap(), gradient);
    assert_eq!(ron::from_str::<RadialGradient>(&named).unwrap(), gradient);
    gradient.focal_offset = UiPosition::CENTER.at_percent(25., -10.);
    assert_eq!(
        ron::from_str::<RadialGradient>(&ron::to_string(&gradient).unwrap()).unwrap(),
        gradient
    );
}
