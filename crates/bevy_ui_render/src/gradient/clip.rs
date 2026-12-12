//! Keep the original triangles for radial gradients. Cutting a rotated quad
//! changes interpolation enough to flip coverage at rounded border edges.
//! Each draw references its own range of inward-facing planes in a shared
//! float texture. WebGL2 can fetch texels without storage buffers or filtering.

use bevy_math::{Affine2, Vec2, Vec4};
use bevy_render::{
    render_resource::*,
    renderer::{RenderDevice, RenderQueue},
};
use bevy_ui::CalculatedClip;

#[derive(Default)]
pub(super) struct ClipEdges {
    planes: Vec<Vec4>,
    texture: Option<Texture>,
}

impl ClipEdges {
    pub(super) fn clear(&mut self) {
        self.planes.clear();
    }

    /// Return a one-based start index, zero for uncut quads, or None for
    /// rejected quads. Each texel stores (normal.xy, bias, end-of-list).
    pub(super) fn append(
        &mut self,
        clip: &CalculatedClip,
        transform: Affine2,
        half_size: Vec2,
    ) -> Option<u32> {
        let start = self.planes.len();
        for region in clip.rects()? {
            // Express the ancestor bounds in the same local coordinates as
            // the interpolated point. No viewport or pixel scale correction.
            let map = region.world_to_clip_local * transform;
            for axis in 0..2 {
                let row = map.matrix2.row(axis);
                let center = map.translation[axis];
                let extent = row.abs().dot(half_size);
                let min = region.rect.min[axis];
                let max = region.rect.max[axis];
                if min >= max || center + extent <= min || center - extent >= max {
                    self.planes.truncate(start);
                    return None;
                }
                if center - extent < min {
                    self.planes.push(Vec4::new(row.x, row.y, center - min, 0.));
                }
                if center + extent > max {
                    self.planes
                        .push(Vec4::new(-row.x, -row.y, max - center, 0.));
                }
            }
        }
        if self.planes.len() == start {
            return Some(0);
        }
        self.planes.last_mut().unwrap().w = 1.;
        Some(start as u32 + 1)
    }

    pub(super) fn upload(&mut self, device: &RenderDevice, queue: &RenderQueue) -> TextureView {
        let count = self.planes.len() as u32;
        let limit = device.limits().max_texture_dimension_2d;
        let width = count.next_power_of_two().min(limit);
        let height = count.div_ceil(width).max(1);
        if self
            .texture
            .as_ref()
            .is_none_or(|t| t.width() < width || t.height() < height)
        {
            self.texture = Some(device.create_texture(&TextureDescriptor {
                label: Some("gradient clip edges"),
                size: Extent3d {
                    width,
                    height: height.next_power_of_two(),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba32Float,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            }));
        }
        let texture = self.texture.as_ref().unwrap();
        if count > 0 {
            self.planes.resize((width * height) as usize, Vec4::ZERO);
            queue.write_texture(
                texture.as_image_copy(),
                bytemuck::cast_slice(&self.planes),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 16),
                    rows_per_image: None,
                },
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
        }
        texture.create_view(&TextureViewDescriptor::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::Rect;

    #[test]
    fn nested_and_reflected_clips_match_world_space_membership() {
        let mut edges = ClipEdges::default();
        let mut clip = CalculatedClip::default();
        let half = Vec2::splat(100.);
        let transform =
            Affine2::from_scale_angle_translation(Vec2::new(-1., 2.), 0.3, Vec2::new(8., -3.));
        clip.push_rect(
            Rect::new(-500., -500., 500., 500.),
            Affine2::from_translation(Vec2::splat(0.25)),
        );
        assert_eq!(edges.append(&clip, transform, half), Some(0));
        for i in 0..8 {
            clip.push_rect(
                Rect::new(-50., -50., 50., 50.),
                Affine2::from_angle(i as f32 * 0.15),
            );
        }
        assert_eq!(edges.append(&clip, transform, half), Some(1));
        assert_eq!(edges.planes.len(), 32);
        for x in -60..60 {
            for y in -30..30 {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let inside = edges
                    .planes
                    .iter()
                    .all(|e| e.x * p.x + e.y * p.y + e.z >= 0.);
                assert_eq!(inside, clip.contains_point(transform.transform_point2(p)));
            }
        }
        assert_eq!(edges.append(&clip, transform, half), Some(33));
        assert!(edges
            .planes
            .iter()
            .enumerate()
            .all(|(i, e)| (e.w == 1.) == (i % 32 == 31)));
    }

    #[test]
    fn rejection_discards_only_pending_edges() {
        let mut edges = ClipEdges::default();
        let mut clip = CalculatedClip::default();
        clip.push_rect(Rect::new(-1., -1., 0., 1.), Affine2::IDENTITY);
        assert_eq!(edges.append(&clip, Affine2::IDENTITY, Vec2::ONE), Some(1));
        clip.push_rect(Rect::new(3., 3., 5., 5.), Affine2::IDENTITY);
        assert_eq!(edges.append(&clip, Affine2::IDENTITY, Vec2::ONE), None);
        assert_eq!(edges.planes.len(), 1);
        edges.clear();
        assert_eq!(
            edges.append(&CalculatedClip::FullyClipped, Affine2::IDENTITY, Vec2::ONE),
            None
        );
        assert!(edges.planes.is_empty());
    }
}
