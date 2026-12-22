use bevy_reflect::{FromReflect, PartialReflect};
use bevy_sdf::RingSize;

/// Applies reflected radius/thickness pairs as a single transaction.
pub fn replace_ring_sizes(
    sizes: &mut [RingSize],
    inputs: &[&dyn PartialReflect],
) -> Result<(), &'static str> {
    if sizes.len() != inputs.len() {
        return Err("Expected one pair per ring");
    }
    let replacements = inputs
        .iter()
        .map(|input| {
            let [radius, thickness] =
                <[f32; 2]>::from_reflect(*input).ok_or("expected radius and thickness")?;
            RingSize::new(radius, thickness)
        })
        .collect::<Result<Vec<_>, _>>()?;
    sizes.copy_from_slice(&replacements);
    Ok(())
}
